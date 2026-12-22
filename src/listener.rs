//! TCP listener: one thread per connected peer.

use std::io;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use socket2::SockRef;

use crate::conn;
use crate::hub::CgaHub;
use crate::note;

// World/Zone/Login use only a few connections.
const PEER_LIMIT: usize = 512;

pub struct CgaService {
    acceptor: TcpListener,
    hub: Arc<CgaHub>,
}

struct Seat(Arc<AtomicUsize>);

impl Drop for Seat {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl CgaService {
    pub fn bind(port: u16, hub: Arc<CgaHub>) -> io::Result<Self> {
        let acceptor = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        note!("gate listening at {}", acceptor.local_addr()?);
        Ok(Self { acceptor, hub })
    }

    pub fn address(&self) -> io::Result<SocketAddr> {
        self.acceptor.local_addr()
    }

    pub fn serve_forever(self) -> ! {
        let busy = Arc::new(AtomicUsize::new(0));
        loop {
            match self.acceptor.accept() {
                Ok((tcp, peer)) => {
                    let seat = Seat(busy.clone());
                    if busy.fetch_add(1, Ordering::SeqCst) >= PEER_LIMIT {
                        note!("peer limit reached, turning away {peer}");
                        continue;
                    }
                    let hub = self.hub.clone();
                    let spawned = thread::Builder::new().spawn(move || {
                        let _seat = seat;
                        host_peer(&tcp, peer, &hub);
                    });
                    if let Err(e) = spawned {
                        note!("could not start a worker: {e}");
                    }
                }
                Err(e) => {
                    note!("incoming peer failed: {e}");
                    thread::sleep(Duration::from_millis(100)); // avoids a hot loop when out of descriptors
                }
            }
        }
    }
}

fn host_peer(tcp: &TcpStream, peer: SocketAddr, hub: &CgaHub) {
    let tuned = tcp
        .set_nodelay(true)
        .and_then(|()| SockRef::from(tcp).set_keepalive(true));
    if let Err(e) = tuned {
        note!("could not tune peer {peer}: {e}");
        return;
    }
    note!("peer {peer} joined");
    if let Err(e) = conn::attend(tcp, hub) {
        note!("peer {peer} left: {e}");
    }
    let _ = tcp.shutdown(Shutdown::Both);
}
