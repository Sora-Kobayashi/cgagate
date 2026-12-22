//! Vault of pending passes: map (pass -> deadline) and a queue in deadline order.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use crate::pass::CgaPass;

pub const PASS_LIFETIME: Duration = Duration::from_secs(600);

// ponytail: no cap on pending passes; keep the port behind a firewall.
#[derive(Default)]
pub struct CgaVault {
    live: HashMap<CgaPass, Instant>,
    by_age: VecDeque<(Instant, CgaPass)>,
}

impl CgaVault {
    pub fn deposit(&mut self, pass: CgaPass, now: Instant) {
        self.prune(now);
        let deadline = now + PASS_LIFETIME;
        self.live.insert(pass, deadline);
        self.by_age.push_back((deadline, pass));
    }

    /// Single use: true only if the pass was issued, not used and not expired.
    pub fn consume(&mut self, pass: &CgaPass, now: Instant) -> bool {
        self.prune(now);
        self.live.remove(pass).is_some()
    }

    /// Expires when deadline <= now.
    fn prune(&mut self, now: Instant) {
        while let Some(&(deadline, pass)) = self.by_age.front() {
            if deadline > now {
                break;
            }
            self.by_age.pop_front();
            if self.live.get(&pass) == Some(&deadline) {
                self.live.remove(&pass);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_use_and_expiry() {
        let mut v = CgaVault::default();
        let t0 = Instant::now();
        let (a, b) = (CgaPass([1; 22]), CgaPass([2; 22]));
        v.deposit(a, t0);
        v.deposit(b, t0);
        assert!(v.consume(&a, t0 + PASS_LIFETIME - Duration::from_secs(1)));
        assert!(!v.consume(&a, t0));
        assert!(!v.consume(&b, t0 + PASS_LIFETIME));
        assert!(v.live.is_empty() && v.by_age.is_empty());
    }
}
