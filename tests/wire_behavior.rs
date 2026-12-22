//! Fake client: speaks the wire protocol byte by byte, without using the server message types.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use cgagate::crypto::CgaCipher;
use cgagate::hub::CgaHub;
use cgagate::listener::CgaService;
use rand::rngs::OsRng;
use rsa::{BigUint, Pkcs1v15Encrypt, RsaPublicKey};

/// Boots the gate on a free port; the clock runs `offset` seconds ahead.
fn boot() -> (SocketAddr, Arc<AtomicU64>) {
    let offset = Arc::new(AtomicU64::new(0));
    let (base, o) = (Instant::now(), offset.clone());
    let clock = Box::new(move || base + Duration::from_secs(o.load(Ordering::SeqCst)));
    let hub = Arc::new(CgaHub::new(clock).unwrap());
    let service = CgaService::bind(0, hub).unwrap();
    let port = service.address().unwrap().port();
    thread::spawn(move || service.serve_forever());
    ((Ipv4Addr::LOCALHOST, port).into(), offset)
}

struct Peer {
    tcp: TcpStream,
    tx: CgaCipher,
    rx: CgaCipher,
}

fn dial_raw(addr: SocketAddr) -> (TcpStream, Vec<u8>) {
    let mut tcp = TcpStream::connect(addr).unwrap();
    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut blob = vec![0; 266];
    tcp.read_exact(&mut blob).unwrap();
    (tcp, blob)
}

impl Peer {
    fn dial(addr: SocketAddr) -> Self {
        Self::dial_after(addr, Duration::ZERO)
    }

    fn dial_after(addr: SocketAddr, pause: Duration) -> Self {
        let (mut tcp, blob) = dial_raw(addr);
        assert_eq!(blob[..8], [0, 1, 0, 0, 2, 0, 0, 0]);
        assert_eq!(blob[264..], [0xff, 0xff]);
        thread::sleep(pause);
        let n = BigUint::from_bytes_be(&blob[8..264]);
        let public = RsaPublicKey::new(n, BigUint::from(65535u32)).unwrap();
        let key = [9, 8, 7, 6, 5];
        let encrypted = public.encrypt(&mut OsRng, Pkcs1v15Encrypt, &key).unwrap();
        tcp.write_all(&encrypted).unwrap();
        Self {
            tcp,
            tx: CgaCipher::new(&key),
            rx: CgaCipher::new(&key),
        }
    }

    fn seal(&mut self, body: &[u8]) -> Vec<u8> {
        let mut frame = (body.len() as u16).to_le_bytes().to_vec();
        let mut body = body.to_vec();
        self.tx.scramble(&mut body);
        frame.extend(body);
        frame
    }

    fn send(&mut self, body: &[u8]) {
        let frame = self.seal(body);
        self.tcp.write_all(&frame).unwrap();
    }

    fn recv(&mut self) -> Vec<u8> {
        let mut len = [0; 2];
        self.tcp.read_exact(&mut len).unwrap();
        let mut body = vec![0; u16::from_le_bytes(len).into()];
        self.tcp.read_exact(&mut body).unwrap();
        self.rx.scramble(&mut body);
        body
    }

    fn request_pass(&mut self, ip: [u8; 4]) -> Vec<u8> {
        let mut body = vec![0, 0];
        body.extend(0x11u32.to_le_bytes()); // req
        body.extend(1234u32.to_le_bytes()); // account
        body.extend(ip);
        body.extend(7u32.to_le_bytes());
        body.extend(3u16.to_le_bytes());
        self.send(&body);
        let reply = self.recv();
        assert_eq!(reply.len(), 28);
        assert_eq!(reply[..6], [2, 0, 0x11, 0, 0, 0]);
        assert_eq!(reply[6..10], 1234u32.to_le_bytes());
        assert_eq!(reply[10..14], ip);
        reply[6..].to_vec()
    }

    fn redeem_pass(&mut self, pass: &[u8]) -> u8 {
        let mut body = vec![1, 0, 0x22, 0, 0, 0];
        body.extend(pass);
        self.send(&body);
        let reply = self.recv();
        assert_eq!(reply.len(), 7);
        assert_eq!(reply[..6], [3, 0, 0x22, 0, 0, 0]);
        reply[6]
    }

    fn code_msg(&mut self, verb: &str, code: &str) {
        let mut body = vec![4, 0];
        body.extend((verb.len() as u16).to_le_bytes());
        body.extend(verb.bytes());
        body.extend(0x33u32.to_le_bytes());
        body.extend((code.len() as u16).to_le_bytes());
        body.extend(code.bytes());
        body.extend((-5i32).to_le_bytes());
        self.send(&body);
    }

    fn claim_code(&mut self, code: &str) -> u16 {
        self.code_msg("check", code);
        let reply = self.recv();
        let mut expected = vec![5, 0, 0x33, 0, 0, 0];
        expected.extend((code.len() as u16).to_le_bytes());
        expected.extend(code.bytes());
        expected.extend((-5i32).to_le_bytes());
        assert_eq!(reply[..reply.len() - 2], expected);
        u16::from_le_bytes([reply[reply.len() - 2], reply[reply.len() - 1]])
    }

    fn assert_closed(mut self) {
        match self.tcp.read(&mut [0; 1]) {
            Ok(0) => {}
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {}
            other => panic!("connection should have closed: {other:?}"),
        }
    }
}

#[test]
fn pass_is_single_use_across_peers() {
    let (addr, _) = boot();
    let mut login = Peer::dial(addr);
    let mut world = Peer::dial(addr);
    let a = login.request_pass([200, 1, 2, 3]);
    let b = login.request_pass([200, 1, 2, 3]);
    assert_ne!(a, b);
    drop(login); // passes do not belong to a connection
    assert_eq!(world.redeem_pass(&a), 1);
    assert_eq!(world.redeem_pass(&a), 0);
    let mut tampered = b.clone();
    tampered[0] ^= 1;
    assert_eq!(world.redeem_pass(&tampered), 0);
    assert_eq!(world.redeem_pass(&b), 1);
}

#[test]
fn pass_expires_after_600s() {
    let (addr, offset) = boot();
    let mut c = Peer::dial(addr);
    let a = c.request_pass([1, 2, 3, 4]);
    let b = c.request_pass([1, 2, 3, 4]);
    offset.store(599, Ordering::SeqCst);
    assert_eq!(c.redeem_pass(&a), 1);
    offset.store(600, Ordering::SeqCst);
    assert_eq!(c.redeem_pass(&b), 0);
}

#[test]
fn forged_pass_is_refused_for_any_address() {
    let (addr, _) = boot();
    let mut c = Peer::dial(addr);
    for ip in [
        [203, 0, 113, 7],
        [192, 168, 0, 5],
        [127, 0, 0, 1],
        [255, 255, 255, 255],
    ] {
        let mut forged = [0u8; 22];
        forged[4..8].copy_from_slice(&ip);
        assert_eq!(c.redeem_pass(&forged), 0, "{ip:?}");
        // a real pass with the same IP is still valid, once
        let real = c.request_pass(ip);
        assert_eq!(c.redeem_pass(&real), 1);
        assert_eq!(c.redeem_pass(&real), 0);
    }
}

#[test]
fn code_claim_drop_and_disconnect() {
    let (addr, _) = boot();
    let mut a = Peer::dial(addr);
    let mut b = Peer::dial(addr);
    assert_eq!(a.claim_code("abc"), 1);
    assert_eq!(b.claim_code("abc"), 0);
    b.code_msg("drop", "abc"); // no reply
    assert_eq!(b.claim_code("abc"), 1);
    assert_eq!(a.claim_code("xyz"), 1);
    drop(a);
    // the release happens when the server notices the EOF
    let deadline = Instant::now() + Duration::from_secs(5);
    while b.claim_code("xyz") == 0 {
        assert!(Instant::now() < deadline, "code was not released");
        thread::yield_now();
    }
    assert_eq!(b.claim_code("abc"), 0, "b's hold must survive a's disconnect");
}

#[test]
fn ignored_input_keeps_connection_and_frames_may_be_coalesced_or_split() {
    let (addr, _) = boot();
    let mut c = Peer::dial(addr);
    c.send(&[6, 0]); // unknown kind
    c.send(&[3, 0, 0, 0, 0, 0, 1]); // reply sent back to us: ignored
    c.code_msg("other", "p"); // unknown verb
    let mut use_zero = vec![1, 0, 0x22, 0, 0, 0];
    use_zero.extend([0; 22]);
    use_zero.extend([0xaa; 3]); // trailing bytes
    let mut two = c.seal(&use_zero);
    two.extend(c.seal(&use_zero));
    for byte in two {
        c.tcp.write_all(&[byte]).unwrap();
    }
    assert_eq!(c.recv()[6], 0);
    assert_eq!(c.recv()[6], 0);
}

#[test]
fn hostile_input_closes_only_that_connection() {
    let (addr, _) = boot();
    // invalid handshake
    let (mut s, _) = dial_raw(addr);
    s.write_all(&[0x42; 256]).unwrap();
    assert!(matches!(s.read(&mut [0; 1]), Ok(0) | Err(_)));
    // empty body, truncated body and string longer than the packet
    for body in [&[][..], &[1], &[0, 0, 1, 2], &[4, 0, 0xff, 0xff, b'c']] {
        let mut c = Peer::dial(addr);
        c.send(body);
        c.assert_closed();
    }
    // len > 0x2000
    for len in [0x2001u16, 0x8000, 0xffff] {
        let mut c = Peer::dial(addr);
        c.tcp.write_all(&len.to_le_bytes()).unwrap();
        c.assert_closed();
    }
    let mut c = Peer::dial(addr);
    let pass = c.request_pass([5, 6, 7, 8]);
    assert_eq!(c.redeem_pass(&pass), 1);
}

/// A failing log (dead pipe reader) must not stop the server from serving.
#[test]
fn survives_broken_stderr() {
    let port = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_cgagate"))
        .args(["-p", &port.to_string()])
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    std::io::BufRead::read_line(&mut log, &mut line).unwrap(); // listening notice
    drop(log);
    let result = std::panic::catch_unwind(|| {
        let mut c = Peer::dial((Ipv4Addr::LOCALHOST, port).into());
        let pass = c.request_pass([1, 2, 3, 4]);
        assert_eq!(c.redeem_pass(&pass), 1);
    });
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(result.is_ok(), "server stopped serving");
}

/// A zone server connects, loads for more than 10 s and only then sends the secret.
#[test]
fn slow_greeting_is_still_served() {
    let (addr, _) = boot();
    let mut c = Peer::dial_after(addr, Duration::from_secs(12));
    let pass = c.request_pass([1, 2, 3, 4]);
    assert_eq!(c.redeem_pass(&pass), 1);
}
