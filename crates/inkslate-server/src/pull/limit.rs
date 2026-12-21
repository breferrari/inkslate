use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);

/// Addresses tracked before finished windows are dropped.
const PRUNE_ABOVE: usize = 4096;

/// Counts requests per client address in one-minute windows.
#[derive(Debug)]
pub(crate) struct RateLimiter {
    per_minute: u32,
    windows: Mutex<HashMap<IpAddr, Window>>,
}

#[derive(Debug)]
struct Window {
    started: Instant,
    count: u32,
}

impl RateLimiter {
    pub(crate) fn new(per_minute: u32) -> Self {
        Self {
            per_minute,
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Records a request and says whether it is within the limit.
    pub(crate) fn allow(&self, address: IpAddr, now: Instant) -> bool {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        if windows.len() > PRUNE_ABOVE {
            windows.retain(|_, window| now.duration_since(window.started) < WINDOW);
        }
        let window = windows.entry(address).or_insert(Window {
            started: now,
            count: 0,
        });
        if now.duration_since(window.started) >= WINDOW {
            *window = Window {
                started: now,
                count: 0,
            };
        }
        window.count = window.count.saturating_add(1);
        window.count <= self.per_minute
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    fn address(last: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, last))
    }

    #[test]
    fn limit_per_address() {
        let limiter = RateLimiter::new(3);
        let now = Instant::now();
        for _ in 0..3 {
            assert!(limiter.allow(address(1), now));
        }
        assert!(!limiter.allow(address(1), now));
        assert!(limiter.allow(address(2), now));
    }

    #[test]
    fn window_resets() {
        let limiter = RateLimiter::new(1);
        let now = Instant::now();
        assert!(limiter.allow(address(1), now));
        assert!(!limiter.allow(address(1), now + Duration::from_secs(59)));
        assert!(limiter.allow(address(1), now + Duration::from_secs(60)));
    }

    #[test]
    fn old_windows_pruned() {
        let limiter = RateLimiter::new(1);
        let now = Instant::now();
        for index in 0..=PRUNE_ABOVE {
            let address = IpAddr::V4(Ipv4Addr::from(u32::try_from(index).unwrap()));
            limiter.allow(address, now);
        }
        limiter.allow(address(1), now + WINDOW);
        assert_eq!(limiter.windows.lock().unwrap().len(), 1);
    }
}
