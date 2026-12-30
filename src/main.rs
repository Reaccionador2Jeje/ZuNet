use anyhow::{Result, anyhow};
use futures::StreamExt;
use libp2p::{identity, mdns, kad, identify, request_response as rr, swarm::{NetworkBehaviour, SwarmEvent}, PeerId, StreamProtocol, Multiaddr};
mod wire;
use wire::{Request, Response, PROTOCOL, MAX_FILE, resource_path};
use tokio::io::{AsyncBufReadExt, BufReader};
use std::{path::PathBuf, time::Duration, collections::HashMap};
mod ipc;
#[derive(NetworkBehaviour)]
struct Behaviour {
    mdns: mdns::tokio::Behaviour,
    kad: kad::Behaviour<kad::store::MemoryStore>,
    identify: identify::Behaviour,
    files: rr::cbor::Behaviour<Request,Response>,
}
fn key(path: &PathBuf) -> Result<identity::Keypair> {
    if path.exists() { return Ok(identity::Keypair::from_protobuf_encoding(&std::fs::read(path)?)?); }
    let k=identity::Keypair::generate_ed25519();
    let mut opts=std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.mode(0o600); }
    use std::io::Write;
    opts.open(path)?.write_all(&k.to_protobuf_encoding()?)?;
    Ok(k)
}
async fn file(root: &PathBuf, path: &str) -> Result<Vec<u8>> {
    let relative=resource_path(path).map_err(|e| anyhow!(e))?;
    let p=tokio::fs::canonicalize(root.join(relative)).await
        .map_err(|_| anyhow!("resource not found"))?;
    if !p.starts_with(root) || !tokio::fs::metadata(&p).await.map_err(|_| anyhow!("resource unavailable"))?.is_file() {
        return Err(anyhow!("invalid path"));
    }
    use tokio::io::AsyncReadExt;
    let mut b=Vec::new();
    tokio::fs::File::open(p).await.map_err(|_| anyhow!("resource unavailable"))?
        .take(MAX_FILE as u64+1).read_to_end(&mut b).await
        .map_err(|_| anyhow!("resource unavailable"))?;
    if b.len()>MAX_FILE { return Err(anyhow!("file too large")); }
    Ok(b)
}
#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String>=std::env::args().collect();
    let root=std::fs::canonicalize(args.get(1).map(String::as_str).unwrap_or("example"))?;
    let k=key(&PathBuf::from(args.get(2).map(String::as_str).unwrap_or("identity.key")))?;
    let id=k.public().to_peer_id();
    let mut swarm=libp2p::SwarmBuilder::with_existing_identity(k).with_tokio().with_quic().with_behaviour(|k| {
        let id=k.public().to_peer_id();
        Ok(Behaviour {
            mdns: mdns::tokio::Behaviour::new(mdns::Config::default(),id)?,
            kad: kad::Behaviour::new(id,kad::store::MemoryStore::new(id)),
            identify: identify::Behaviour::new(identify::Config::new("/zunet/2".into(),k.public())),
            files: rr::cbor::Behaviour::new([(StreamProtocol::new(PROTOCOL),rr::ProtocolSupport::Full)],rr::Config::default().with_request_timeout(Duration::from_secs(20))),
        })
    })?.with_swarm_config(|cfg| cfg.with_idle_connection_timeout(Duration::from_secs(35))).build();
    swarm.listen_on("/ip4/0.0.0.0/udp/0/quic-v1".parse()?)?;
    swarm.behaviour_mut().kad.set_mode(Some(kad::Mode::Server));
    println!("ZuNet peer: {id}\nCommands: dial MULTIADDR | get PEER PATH | find PEER | peers | quit");
    let (tx, mut rx)=tokio::sync::mpsc::channel(32);
    let mut pending=HashMap::new();
    let mut names: HashMap<String,PeerId>=HashMap::new();
    let registry=PathBuf::from(args.get(3).map(String::as_str).unwrap_or("names.tsv"));
    if let Ok(data)=std::fs::read_to_string(&registry) {
        for line in data.lines() { if let Some((name,p))=line.split_once('\t') { if let Ok(p)=p.parse() { names.insert(name.into(),p); } } }
    }
    let socket=PathBuf::from(args.get(4).map(String::as_str).unwrap_or("zunet.sock"));
    let _guard=ipc::start(&socket,tx)?;
    // A service may have no terminal. Explicit headless mode ignores stdin.
    let headless=args.get(5).is_some_and(|arg| arg=="--headless");
    let mut lines=BufReader::new(tokio::io::stdin()).lines();
    loop { tokio::select! {
        Some(cmd)=rx.recv()=> {
            match cmd {
                ipc::Command::Get{url,reply}=>{
                    let Some((name,path))=ipc::parse_url(&url) else {let _=reply.send(Err("invalid URL".into()));continue;};
                    let Some(peer)=names.get(name).copied() else {let _=reply.send(Err("unknown name".into()));continue;};
                    if peer==id {let _=reply.send(file(&root,path).await.map_err(|e|e.to_string()));}
                    else if pending.len()>=64 {let _=reply.send(Err("busy".into()));}
                    else {let req=swarm.behaviour_mut().files.send_request(&peer,Request{path:path.into()});pending.insert(req,reply);}
                },
                ipc::Command::Register{name,peer,reply}=>{
                    let result=(|| -> Result<Vec<u8>> {
                        if !ipc::valid_name(&name){return Err(anyhow!("invalid name"));}
                        let peer:PeerId=peer.parse()?;
                        let mut next=names.clone();next.insert(name,peer);
                        let data=next.iter().map(|(n,p)|format!("{n}\\t{p}\\n")).collect::<String>().replace("\\t","\t").replace("\\n","\n");
                        let tmp=registry.with_extension("tmp");std::fs::write(&tmp,data)?;std::fs::rename(tmp,&registry)?;names=next;
                        Ok(b"registered".to_vec())
                    })();let _=reply.send(result.map_err(|e|e.to_string()));
                },
            }
        },
        line=lines.next_line(), if !headless=> {
            let Some(line)=line? else {break};
            let mut a=line.splitn(3,' ');
            match a.next().unwrap_or("") {
                "quit"=>break,
                "dial"=>{if let Some(addr)=a.next().and_then(|s|s.parse::<Multiaddr>().ok()) {if let Err(e)=swarm.dial(addr){eprintln!("{e}");}}},
                "get"=>{if let Some(peer)=a.next().and_then(|s|s.parse::<PeerId>().ok()) {swarm.behaviour_mut().files.send_request(&peer,Request{path:a.next().unwrap_or("").into()});}},
                "find"=>{if let Some(peer)=a.next().and_then(|s|s.parse::<PeerId>().ok()) {swarm.behaviour_mut().kad.get_closest_peers(peer);}},
                "peers"=>{for p in swarm.connected_peers(){println!("{p}");}},
                _=>eprintln!("unknown command"),
            }
        },
        event=swarm.select_next_some()=>match event {
            SwarmEvent::NewListenAddr{address,..}=>println!("Listening: {address}/p2p/{id}"),
            SwarmEvent::ConnectionClosed{peer_id,cause,..}=>eprintln!("Disconnected {peer_id}: {cause:?}"),
            SwarmEvent::Behaviour(BehaviourEvent::Mdns(mdns::Event::Discovered(peers)))=>for (p,a) in peers {
                swarm.behaviour_mut().kad.add_address(&p,a.clone());
                let _=swarm.dial(a.with(libp2p::multiaddr::Protocol::P2p(p)));
            },
            SwarmEvent::Behaviour(BehaviourEvent::Identify(identify::Event::Received{peer_id,info,..}))=>for a in info.listen_addrs {swarm.behaviour_mut().kad.add_address(&peer_id,a);},
            SwarmEvent::Behaviour(BehaviourEvent::Files(rr::Event::Message{message,..}))=>match message {
                rr::Message::Request{request,channel,..}=>{
                    let response=match file(&root,&request.path).await {Ok(data)=>Response{data,error:None},Err(e)=>Response{data:vec![],error:Some(e.to_string())}};
                    let _=swarm.behaviour_mut().files.send_response(channel,response);
                },
                rr::Message::Response{request_id,response}=>{
                    if let Some(reply)=pending.remove(&request_id) {let _=reply.send(match response.error {Some(e)=>Err(e),None=>Ok(response.data)});}
                    else if let Some(e)=response.error {eprintln!("{e}");} else {println!("{}",String::from_utf8_lossy(&response.data));}
                },
            },
            SwarmEvent::Behaviour(BehaviourEvent::Kad(e))=>println!("{e:?}"),
            SwarmEvent::Behaviour(BehaviourEvent::Files(rr::Event::OutboundFailure{request_id,error,..}))=>{if let Some(reply)=pending.remove(&request_id){let _=reply.send(Err(error.to_string()));}else{eprintln!("{error}");}},
            SwarmEvent::Behaviour(BehaviourEvent::Files(e))=>eprintln!("{e:?}"),
            _=>{},
        }
    }}
    Ok(())
}
