//! RSA+RC4 handshake and frames [u16 len][RC4(body)].

use std::io::{self, BufReader, Read, Write};
use std::net::TcpStream;

use crate::crypto::{CgaCipher, MODULUS_LEN};
use crate::hub::CgaHub;

pub const MAX_FRAME: usize = 0x2000;

fn reject(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// Serves a peer until it drops. Every error closes the connection.
pub fn attend(tcp: &TcpStream, hub: &CgaHub) -> io::Result<()> {
    let mut reader = BufReader::new(tcp);
    let mut writer = tcp;

    // No deadline for the secret to arrive: a zone server connects, loads for several seconds and
    // only then sends it.
    // ponytail: silent peers hold a seat up to the connection limit; keep the port behind a firewall.
    writer.write_all(&hub.keys.greeting())?;
    let mut sealed = [0; MODULUS_LEN];
    reader.read_exact(&mut sealed)?;
    let secret = hub
        .keys
        .unseal(&sealed)
        .ok_or_else(|| reject("unusable cipher secret"))?;

    // Same key, two independent streams.
    let (mut inbound, mut outbound) = (CgaCipher::new(&secret), CgaCipher::new(&secret));
    let link = hub.attach();
    loop {
        let mut header = [0; 2];
        reader.read_exact(&mut header)?;
        let len = usize::from(u16::from_le_bytes(header));
        if len > MAX_FRAME {
            return Err(reject("frame too long"));
        }
        let mut body = vec![0; len];
        reader.read_exact(&mut body)?;
        inbound.scramble(&mut body);

        let reply = link.handle(&body).map_err(|_| reject("frame body too short"))?;
        if let Some(mut reply) = reply {
            // A reply is never longer than the request (MAX_FRAME), so it fits in u16.
            let mut frame = (reply.len() as u16).to_le_bytes().to_vec();
            outbound.scramble(&mut reply);
            frame.append(&mut reply);
            writer.write_all(&frame)?;
        }
    }
}
