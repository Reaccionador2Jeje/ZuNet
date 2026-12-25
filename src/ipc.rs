use tokio::{net::UnixListener,io::{AsyncReadExt,AsyncWriteExt},sync::{mpsc,oneshot}};
use std::{path::{Path,PathBuf},os::unix::fs::PermissionsExt,time::Duration};
type Reply=oneshot::Sender<Result<Vec<u8>,String>>;
pub enum Command { Get{url:String,reply:Reply}, Register{name:String,peer:String,reply:Reply} }
pub fn valid_name(n:&str)->bool { n.len()<=253 && n.strip_suffix(".zu").is_some_and(|s| !s.is_empty() && s.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-')) }
pub fn parse_url(u:&str)->Option<(&str,&str)> {let u=u.strip_prefix("zu://")?;let (n,p)=u.split_once('/').unwrap_or((u,""));valid_name(n).then_some((n,p))}
pub struct Guard(PathBuf);
impl Drop for Guard {fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
pub fn start(path:&Path,tx:mpsc::Sender<Command>)->anyhow::Result<Guard>{
    let listener=UnixListener::bind(path)?;
    let guard=Guard(path.to_owned());
    std::fs::set_permissions(path,std::fs::Permissions::from_mode(0o600))?;
    let limit=std::sync::Arc::new(tokio::sync::Semaphore::new(32));
    tokio::spawn(async move {while let Ok((mut s,_))=listener.accept().await {
        let Ok(permit)=limit.clone().try_acquire_owned() else {continue;};
        let tx=tx.clone();tokio::spawn(async move {
            let _permit=permit;
            let _=tokio::time::timeout(Duration::from_secs(30),async {
                let n=s.read_u32().await? as usize;
                if n>4096{return Ok::<(),std::io::Error>(());}
                let mut b=vec![0;n];s.read_exact(&mut b).await?;
                let line=String::from_utf8_lossy(&b);let (reply,rx)=oneshot::channel();
                let cmd=if let Some(url)=line.strip_prefix("GET "){Command::Get{url:url.into(),reply}}
                else if let Some((name,peer))=line.strip_prefix("REGISTER ").and_then(|x|x.split_once(' ')){Command::Register{name:name.into(),peer:peer.into(),reply}}
                else {return Ok(());};
                if tx.send(cmd).await.is_err(){return Ok(());}
                let (status,data)=match rx.await {Ok(Ok(b))=>(0,b),Ok(Err(e))=>(1,e.into_bytes()),Err(_)=>(1,b"node stopped".to_vec())};
                s.write_u8(status).await?;s.write_u32(data.len() as u32).await?;s.write_all(&data).await?;Ok(())
            }).await;
        });
    }});
    Ok(guard)
}
#[cfg(test)] mod tests {use super::*;#[test]fn urls(){assert_eq!(parse_url("zu://atdev.zu/a"),Some(("atdev.zu","a")));assert!(parse_url("http://atdev.zu").is_none());}}
