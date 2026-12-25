use anyhow::{Result, anyhow};
use futures::StreamExt;
use libp2p::{identity, mdns, kad, identify, request_response as rr, swarm::{NetworkBehaviour, SwarmEvent}, PeerId, StreamProtocol, Multiaddr};
use serde::{Serialize, Deserialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use std::{path::PathBuf, time::Duration};
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Request { path: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Response { data: Vec<u8>, error: Option<String> }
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
    let p=root.join(if path.is_empty() { "index.html" } else { path.trim_start_matches('/') });
    let p=tokio::fs::canonicalize(p).await?;
    if !p.starts_with(root) || !tokio::fs::metadata(&p).await?.is_file() { return Err(anyhow!("invalid path")); }
    use tokio::io::AsyncReadExt;
    let mut b=Vec::new();
    tokio::fs::File::open(p).await?.take(1024*1024+1).read_to_end(&mut b).await?;
    if b.len()>1024*1024 { return Err(anyhow!("file too large")); }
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
            files: rr::cbor::Behaviour::new([(StreamProtocol::new("/zunet/files/2"),rr::ProtocolSupport::Full)],rr::Config::default().with_request_timeout(Duration::from_secs(20))),
        })
    })?.build();
    swarm.listen_on("/ip4/0.0.0.0/udp/0/quic-v1".parse()?)?;
    swarm.behaviour_mut().kad.set_mode(Some(kad::Mode::Server));
    println!("ZuNet peer: {id}\nCommands: dial MULTIADDR | get PEER PATH | find PEER | peers | quit");
    let mut lines=BufReader::new(tokio::io::stdin()).lines();
    loop { tokio::select! {
        line=lines.next_line()=> {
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
                rr::Message::Response{response,..}=>if let Some(e)=response.error {eprintln!("{e}")} else {println!("{}",String::from_utf8_lossy(&response.data));},
            },
            SwarmEvent::Behaviour(BehaviourEvent::Kad(e))=>println!("{e:?}"),
            SwarmEvent::Behaviour(BehaviourEvent::Files(e))=>eprintln!("{e:?}"),
            _=>{},
        }
    }}
    Ok(())
}
