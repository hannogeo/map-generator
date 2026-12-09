//! Deduplication set for panorama ids.
//!
//! A long run keeps two id sets: every found panorama, and every panorama a
//! walk claimed (links, timeline entries, rejected captures). With "check
//! links" on the second one holds several ids per found location and easily
//! reaches millions of entries.
//!
//! Storing each id as a `String` cost an allocation plus a 24 byte header, and
//! every generator had to take one global mutex to touch the set. This keeps a
//! 128 bit fingerprint per id in 16 shards instead, so a few million ids fit in
//! tens of megabytes and the generators rarely wait for each other.

use std::collections::HashSet;
use std::sync::Mutex;

const SHARDS: usize = 16;

fn mix(mut value: u64) -> u64 {
    value ^= value >> 33;
    value = value.wrapping_mul(0xff51_afd7_ed55_8ccd);
    value ^= value >> 33;
    value = value.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    value ^ (value >> 33)
}

/// FNV-1a in two lanes, then avalanched. 128 bits put the chance of two
/// different ids colliding at a few million entries far below any realistic
/// failure rate (no observable behaviour depends on keeping the strings).
fn fingerprint(id: &str) -> u128 {
    let mut a: u64 = 0xcbf2_9ce4_8422_2325;
    let mut b: u64 = 0x9e37_79b9_7f4a_7c15;
    for &byte in id.as_bytes() {
        let byte = u64::from(byte);
        a = (a ^ byte).wrapping_mul(0x0000_0100_0000_01b3);
        b = (b ^ byte.wrapping_add(0x9e37_79b9_7f4a_7c15))
            .rotate_left(27)
            .wrapping_mul(0x94d0_49bb_1331_11eb);
    }
    let low = mix(a);
    let high = mix(b ^ low);
    (u128::from(high) << 64) | u128::from(low)
}

#[derive(Default)]
pub struct IdSet {
    shards: Box<[Mutex<HashSet<u128>>]>,
}

impl Clone for IdSet {
    fn clone(&self) -> Self {
        Self {
            shards: self
                .shards
                .iter()
                .map(|shard| {
                    Mutex::new(shard.lock().map(|set| set.clone()).unwrap_or_default())
                })
                .collect(),
        }
    }
}

impl IdSet {
    pub fn new() -> Self {
        Self {
            shards: (0..SHARDS)
                .map(|_| Mutex::new(HashSet::new()))
                .collect(),
        }
    }

    pub fn from_ids<I, S>(ids: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let set = Self::new();
        for id in ids {
            set.insert(id.as_ref());
        }
        set
    }

    fn shard(&self, fingerprint: u128) -> &Mutex<HashSet<u128>> {
        &self.shards[(fingerprint >> 120) as usize & (SHARDS - 1)]
    }

    /// True when the id was not in the set yet.
    pub fn insert(&self, id: &str) -> bool {
        let key = fingerprint(id);
        match self.shard(key).lock() {
            Ok(mut set) => set.insert(key),
            // A poisoned shard behaves like the old `Mutex<HashSet<String>>`:
            // the id counts as not newly inserted.
            Err(_) => false,
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        let key = fingerprint(id);
        self.shard(key)
            .lock()
            .map(|set| set.contains(&key))
            .unwrap_or(false)
    }

    pub fn remove(&self, id: &str) {
        let key = fingerprint(id);
        if let Ok(mut set) = self.shard(key).lock() {
            set.remove(&key);
        }
    }

    pub fn len(&self) -> usize {
        self.shards
            .iter()
            .map(|shard| shard.lock().map(|set| set.len()).unwrap_or(0))
            .sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_reports_only_new_ids() {
        let set = IdSet::new();
        assert!(set.insert("abcdefghijklmnopqrstuv"));
        assert!(!set.insert("abcdefghijklmnopqrstuv"));
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn removal_frees_an_id() {
        let set = IdSet::new();
        set.insert("abcdefghijklmnopqrstuv");
        set.remove("abcdefghijklmnopqrstuv");
        assert!(!set.contains("abcdefghijklmnopqrstuv"));
        assert!(set.insert("abcdefghijklmnopqrstuv"));
    }

    #[test]
    fn clones_do_not_share_state() {
        let set = IdSet::from_ids(["one", "two"]);
        let clone = set.clone();
        assert!(clone.contains("one") && clone.contains("two"));
        clone.insert("three");
        assert!(!set.contains("three"));
    }

    #[test]
    fn ids_spread_across_shards() {
        let set = IdSet::new();
        for index in 0..1024 {
            set.insert(&format!("pano-{index:06}"));
        }
        assert_eq!(set.len(), 1024);
        // One hot shard would mean the shard selector barely uses the hash.
        let largest = set
            .shards
            .iter()
            .map(|shard| shard.lock().map(|set| set.len()).unwrap_or(0))
            .max()
            .unwrap_or(0);
        assert!(largest < 1024 / 2, "ids are not spread across shards");
    }
}
