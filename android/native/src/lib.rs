use anyhow::{anyhow, bail, Result};
use futures::StreamExt;
use jni::{JNIEnv, objects::{JObject,JString}, sys::jbyteArray};
use libp2p::{identity, multiaddr::Protocol, request_response as rr, swarm::SwarmEvent, Multiaddr, PeerId, StreamProtocol};
use std::{path::Path, sync::Mutex, time::Duration};
#[path = "../../../src/wire.rs"]
mod wire;
use wire::{Request,Response,PROTOCOL,MAX_FILE,resource_path};
static KEY_LOCK: Mutex<()> = Mutex::new(());

fn key(path: &Path) -> Result<identity::Keypair> {
    let _lock = KEY_LOCK.lock().map_err(|_| anyhow!("identity lock failed"))?;
    if path.exists() { return Ok(identity::Keypair::from_protobuf_encoding(&std::fs::read(path)?)?); }
    let key = identity::Keypair::generate_ed25519();
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.create_new(true).write(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.mode(0o600); }
    let mut f = opts.open(path)?;
    f.write_all(&key.to_protobuf_encoding()?)?;
    f.sync_all()?;
    Ok(key)
}
pub fn peer_id(path: &Path) -> Result<String> { Ok(key(path)?.public().to_peer_id().to_string()) }

fn endpoint(address: &str) -> Result<(Multiaddr,PeerId)> {
    let addr: Multiaddr = address.parse()?;
    let parts: Vec<_> = addr.iter().collect();
    match parts.as_slice() {
        [Protocol::Ip4(_), Protocol::Udp(port), Protocol::QuicV1, Protocol::P2p(peer)] |
        [Protocol::Ip6(_), Protocol::Udp(port), Protocol::QuicV1, Protocol::P2p(peer)] if *port > 0 => Ok((addr.clone(),*peer)),
        _ => bail!("Expected /ip4/ADDRESS/udp/PORT/quic-v1/p2p/PEER_ID (or ip6)"),
    }
}
fn resource(path:&str) -> Result<String> {
    resource_path(path).map_err(|e| anyhow!(e))
}
pub fn fetch(identity_path:&Path,address:&str,path:&str)->Result<Vec<u8>> {
    let (addr,peer)=endpoint(address)?;
    let path=resource(path)?;
    let k=key(identity_path)?;
    let rt=tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    rt.block_on(async move {
        tokio::time::timeout(Duration::from_secs(25), async move {
            let mut swarm=libp2p::SwarmBuilder::with_existing_identity(k).with_tokio().with_quic()
                .with_behaviour(|_| rr::cbor::Behaviour::<Request,Response>::new(
                    [(StreamProtocol::new(PROTOCOL),rr::ProtocolSupport::Outbound)],
                    rr::Config::default().with_request_timeout(Duration::from_secs(18))))?
                .with_swarm_config(|cfg| cfg.with_idle_connection_timeout(Duration::from_secs(35))).build();
            swarm.dial(addr)?;
            let mut request_id=None;
            loop {
                match swarm.select_next_some().await {
                    SwarmEvent::ConnectionEstablished{peer_id,..} if peer_id==peer && request_id.is_none() => {
                        request_id=Some(swarm.behaviour_mut().send_request(&peer,Request{path:path.clone()}));
                    },
                    SwarmEvent::OutgoingConnectionError{error,..} => bail!("Connection failed: {error}"),
                    SwarmEvent::ConnectionClosed{peer_id,cause,num_established,..} if peer_id==peer && num_established==0 => bail!("Connection closed before response: {cause:?}"),
                    SwarmEvent::Behaviour(rr::Event::Message{peer:p,message:rr::Message::Response{request_id:id,response},..}) if p==peer && Some(id)==request_id => {
                        if let Some(e)=response.error { bail!("Remote node: {e}"); }
                        if response.data.len()>MAX_FILE { bail!("Resource too large"); }
                        return Ok(response.data);
                    },
                    SwarmEvent::Behaviour(rr::Event::OutboundFailure{request_id:id,error,..}) if Some(id)==request_id => bail!("Request failed: {error}"),
                    _ => {}
                }
            }
        }).await.map_err(|_| anyhow!("Connection timed out"))?
    })
}
fn java_string(env:&mut JNIEnv<'_>, value:&JString<'_>)->Result<String> {
    Ok(env.get_string(value)?.into())
}
fn result_bytes(env:&mut JNIEnv<'_>, result:Result<Vec<u8>>)->jbyteArray {
    match result {
        Ok(bytes)=>match env.byte_array_from_slice(&bytes) { Ok(a)=>a.into_raw(), Err(_)=>std::ptr::null_mut() },
        Err(e)=>{let _=env.throw_new("java/io/IOException",e.to_string());std::ptr::null_mut()}
    }
}
#[no_mangle]
pub extern "system" fn Java_org_atdev_zunet_NativeCore_fetch(mut env:JNIEnv, _this:JObject, identity:JString, address:JString, path:JString)->jbyteArray {
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let identity=java_string(&mut env,&identity)?;
        let address=java_string(&mut env,&address)?;
        let path=java_string(&mut env,&path)?;
        fetch(Path::new(&identity),&address,&path)
    })).unwrap_or_else(|_|Err(anyhow!("Native network failure")));
    result_bytes(&mut env,result)
}
#[no_mangle]
pub extern "system" fn Java_org_atdev_zunet_NativeCore_validateEndpoint(mut env:JNIEnv, _this:JObject, address:JString)->jbyteArray {
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let address=java_string(&mut env,&address)?;
        let (addr,_)=endpoint(&address)?;
        Ok(addr.to_string().into_bytes())
    })).unwrap_or_else(|_|Err(anyhow!("Native address validation failed")));
    result_bytes(&mut env,result)
}
#[no_mangle]
pub extern "system" fn Java_org_atdev_zunet_NativeCore_identity(mut env:JNIEnv, _this:JObject, identity:JString)->jbyteArray {
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let identity=java_string(&mut env,&identity)?;
        Ok(peer_id(Path::new(&identity))?.into_bytes())
    })).unwrap_or_else(|_|Err(anyhow!("Native identity failure")));
    result_bytes(&mut env,result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_invalid_endpoints(){assert!(endpoint("/ip4/127.0.0.1/tcp/7070").is_err());}
    #[test] fn rejects_traversal(){assert!(resource("/../secret").is_err());assert_eq!(resource("/index.html").unwrap(),"index.html");}
}
