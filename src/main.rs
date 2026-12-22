use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use cgagate::{hub::CgaHub, listener::CgaService, note};

/// Accepts `-p 7777` and `-p7777`.
fn port_from_args(mut args: impl Iterator<Item = String>) -> Option<u16> {
    let mut port = None;
    while let Some(a) = args.next() {
        if let Some(rest) = a.strip_prefix("-p") {
            let value = if rest.is_empty() {
                args.next()?
            } else {
                rest.to_string()
            };
            port = value.parse().ok().filter(|&p| p != 0);
        }
    }
    port
}

fn main() -> ExitCode {
    let Some(port) = port_from_args(std::env::args().skip(1)) else {
        eprintln!("usage: cgagate -p <port>");
        return ExitCode::FAILURE;
    };
    let hub = match CgaHub::new(Box::new(Instant::now)) {
        Ok(h) => Arc::new(h),
        Err(e) => {
            note!("could not create the boot key pair: {e}");
            return ExitCode::FAILURE;
        }
    };
    match CgaService::bind(port, hub) {
        Ok(service) => service.serve_forever(),
        Err(e) => {
            note!("cannot listen on port {port}: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::port_from_args;

    fn p(a: &[&str]) -> Option<u16> {
        port_from_args(a.iter().map(|s| s.to_string()))
    }

    #[test]
    fn port_flag() {
        assert_eq!(p(&["-p", "7777"]), Some(7777));
        assert_eq!(p(&["-p7777"]), Some(7777));
        for bad in [&[][..], &["-p"], &["-p", "x"], &["-p", "70000"], &["-p", "0"]] {
            assert_eq!(p(bad), None);
        }
    }
}
