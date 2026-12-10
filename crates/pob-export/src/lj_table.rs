//! A LuaJIT table restricted to number keys, reproducing `lj_tab.c`'s layout so
//! `pairs` visits keys in the same order the Lua exporter does. String-keyed
//! tables cannot be reproduced this way: LuaJIT hashes strings by a per-process
//! random seed, so their `pairs` order differs between runs of the Lua tool too.

const MAX_ABITS: usize = 28;
const MAX_ASIZE: u32 = (1 << (MAX_ABITS - 1)) + 1;

struct Node<V> {
    key: Option<f64>,
    val: Option<V>,
    next: Option<usize>,
}

pub struct LjTable<V> {
    array: Vec<Option<V>>,
    /// Empty means no hash part (LuaJIT's shared `nilnode`).
    nodes: Vec<Node<V>>,
    freetop: usize,
}

impl<V> Default for LjTable<V> {
    fn default() -> Self {
        Self { array: Vec::new(), nodes: Vec::new(), freetop: 0 }
    }
}

impl<V> LjTable<V> {
    pub fn new() -> Self {
        Self::default()
    }

    /// `t[key] = val` (`None` assigns nil, which still allocates a slot for an absent key).
    pub fn set(&mut self, key: f64, val: Option<V>) {
        assert!(!key.is_nan(), "table index is NaN");
        let key = if key == 0.0 { 0.0 } else { key };
        let slot = self.slot(key);
        *self.value_mut(slot) = val;
    }

    pub fn get(&self, key: f64) -> Option<&V> {
        match self.find(key)? {
            Slot::Array(i) => self.array[i].as_ref(),
            Slot::Node(i) => self.nodes[i].val.as_ref(),
        }
    }

    /// `table.insert(t, val)`.
    pub fn push(&mut self, val: V) {
        let n = self.len();
        self.set((n + 1) as f64, Some(val));
    }

    /// `#t`.
    pub fn len(&self) -> usize {
        let mut hi = self.array.len().saturating_sub(1);
        if hi > 0 && self.array[hi].is_none() {
            let mut lo = 0;
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if self.array[mid].is_none() { hi = mid } else { lo = mid }
            }
            return lo;
        }
        if self.nodes.is_empty() {
            return hi;
        }
        self.len_slow(hi)
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// `pairs(t)` order: the array part, then hash nodes by slot.
    pub fn iter(&self) -> impl Iterator<Item = (f64, &V)> {
        let array = self.array.iter().enumerate().filter_map(|(i, v)| v.as_ref().map(|v| (i as f64, v)));
        let hash = self.nodes.iter().filter_map(|n| n.val.as_ref().map(|v| (n.key.unwrap(), v)));
        array.chain(hash)
    }

    fn len_slow(&self, hi: usize) -> usize {
        let present = |k: usize| self.get(k as f64).is_some();
        let mut lo = hi;
        let mut hi = hi + 1;
        while present(hi) {
            lo = hi;
            hi += hi;
            if hi > 0x7fff_ffff - 2 {
                let mut lo = 1;
                while present(lo) {
                    lo += 1;
                }
                return lo - 1;
            }
        }
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if present(mid) { lo = mid } else { hi = mid }
        }
        lo
    }

    fn value_mut(&mut self, slot: Slot) -> &mut Option<V> {
        match slot {
            Slot::Array(i) => &mut self.array[i],
            Slot::Node(i) => &mut self.nodes[i].val,
        }
    }

    fn find(&self, key: f64) -> Option<Slot> {
        if let Some(k) = as_index(key)
            && (k as usize) < self.array.len()
        {
            return Some(Slot::Array(k as usize));
        }
        let mut n = self.main_pos(key)?;
        loop {
            if self.nodes[n].key == Some(key) {
                return Some(Slot::Node(n));
            }
            n = self.nodes[n].next?;
        }
    }

    /// `lj_tab_set`: the existing slot for `key`, or a new one.
    fn slot(&mut self, key: f64) -> Slot {
        match self.find(key) {
            Some(s) => s,
            None => self.new_key(key),
        }
    }

    fn main_pos(&self, key: f64) -> Option<usize> {
        if self.nodes.is_empty() {
            return None;
        }
        let bits = key.to_bits();
        let h = hashrot(bits as u32, ((bits >> 32) as u32) << 1);
        Some((h & (self.nodes.len() as u32 - 1)) as usize)
    }

    /// `lj_tab_newkey`, including Brent's variation for collisions.
    fn new_key(&mut self, key: f64) -> Slot {
        let Some(mut n) = self.main_pos(key) else {
            self.rehash(key);
            return self.slot(key);
        };
        if self.nodes[n].val.is_some() {
            let free = loop {
                if self.freetop == 0 {
                    self.rehash(key);
                    return self.slot(key);
                }
                self.freetop -= 1;
                if self.nodes[self.freetop].key.is_none() {
                    break self.freetop;
                }
            };
            let mut collide = self.main_pos(self.nodes[n].key.unwrap()).unwrap();
            if collide != n {
                while self.nodes[collide].next != Some(n) {
                    collide = self.nodes[collide].next.unwrap();
                }
                self.nodes[collide].next = Some(free);
                let moved_val = self.nodes[n].val.take();
                self.nodes[free].key = self.nodes[n].key;
                self.nodes[free].val = moved_val;
                self.nodes[free].next = self.nodes[n].next.take();
                self.rechain(free, n);
            } else {
                self.nodes[free].next = self.nodes[n].next;
                self.nodes[n].next = Some(free);
                n = free;
            }
        }
        self.nodes[n].key = Some(key);
        Slot::Node(n)
    }

    /// Re-anchors keys that were resurrected through the moved node (see `lj_tab_newkey`).
    fn rechain(&mut self, mut free: usize, n: usize) {
        while let Some(nn) = self.nodes[free].next {
            let hits_n = self.nodes[nn].val.is_some() && self.main_pos(self.nodes[nn].key.unwrap()) == Some(n);
            if !hits_n {
                free = nn;
                continue;
            }
            self.nodes[free].next = self.nodes[nn].next;
            self.nodes[nn].next = self.nodes[n].next;
            self.nodes[n].next = Some(nn);
            while let Some(nn) = self.nodes[free].next {
                if self.nodes[nn].val.is_none() {
                    free = nn;
                    continue;
                }
                let mn = self.main_pos(self.nodes[nn].key.unwrap()).unwrap();
                if mn != free && mn != nn {
                    self.nodes[free].next = self.nodes[nn].next;
                    self.nodes[nn].next = self.nodes[mn].next;
                    self.nodes[mn].next = Some(nn);
                } else {
                    free = nn;
                }
            }
            break;
        }
    }

    /// `rehashtab`: picks new array/hash sizes counting `extra` as already present.
    fn rehash(&mut self, extra: f64) {
        let mut bins = [0u32; MAX_ABITS];
        let mut narray = self.count_array(&mut bins);
        let mut total = 1 + narray;
        for node in &self.nodes {
            if node.val.is_some() {
                narray += count_int(node.key.unwrap(), &mut bins);
                total += 1;
            }
        }
        narray += count_int(extra, &mut bins);
        let (asize, na) = best_asize(&bins, narray);
        total -= na;
        self.resize(asize as usize, hsize_to_hbits(total));
    }

    fn count_array(&self, bins: &mut [u32; MAX_ABITS]) -> u32 {
        let asize = self.array.len();
        if asize == 0 {
            return 0;
        }
        let mut na = 0;
        let mut i = 0usize;
        for (b, bin) in bins.iter_mut().enumerate() {
            let mut top = 2usize << b;
            if top >= asize {
                top = asize - 1;
                if i > top {
                    break;
                }
            }
            let mut n = 0;
            while i <= top {
                if self.array[i].is_some() {
                    n += 1;
                }
                i += 1;
            }
            *bin += n;
            na += n;
        }
        na
    }

    /// `lj_tab_resize`.
    fn resize(&mut self, asize: usize, hbits: u32) {
        let old_asize = self.array.len();
        if asize > old_asize {
            self.array.resize_with(asize, || None);
        }
        let old_nodes = std::mem::take(&mut self.nodes);
        if hbits > 0 {
            let size = 1usize << hbits;
            self.nodes = (0..size).map(|_| Node { key: None, val: None, next: None }).collect();
            self.freetop = size;
        } else {
            self.freetop = 0;
        }
        if asize < old_asize {
            let moved: Vec<(usize, V)> = self.array.drain(asize..).enumerate().filter_map(|(i, v)| v.map(|v| (asize + i, v))).collect();
            for (k, v) in moved {
                let slot = self.slot(k as f64);
                *self.value_mut(slot) = Some(v);
            }
        }
        for node in old_nodes {
            if let Some(v) = node.val {
                let slot = self.slot(node.key.unwrap());
                *self.value_mut(slot) = Some(v);
            }
        }
    }
}

enum Slot {
    Array(usize),
    Node(usize),
}

/// The key as an int32 array index candidate, when it is one exactly.
fn as_index(key: f64) -> Option<u32> {
    let k = key as i32;
    (k as f64 == key && k >= 0).then_some(k as u32)
}

fn count_int(key: f64, bins: &mut [u32; MAX_ABITS]) -> u32 {
    let k = key as i64;
    if k as f64 != key || k < i32::MIN as i64 || k > i32::MAX as i64 || (k as u32) >= MAX_ASIZE {
        return 0;
    }
    let k = k as u32;
    let bin = if k > 2 { fls(k - 1) } else { 0 };
    bins[bin as usize] += 1;
    1
}

fn best_asize(bins: &[u32; MAX_ABITS], narray: u32) -> (u32, u32) {
    let (mut sz, mut na, mut sum) = (0u32, 0u32, 0u32);
    let mut b = 0;
    while b < MAX_ABITS && 2 * narray > (1u32 << b) && sum != narray {
        if bins[b] > 0 {
            sum += bins[b];
            if 2 * sum > (1u32 << b) {
                sz = (2u32 << b) + 1;
                na = sum;
            }
        }
        b += 1;
    }
    (sz, na)
}

fn hsize_to_hbits(s: u32) -> u32 {
    match s {
        0 => 0,
        1 => 1,
        _ => 1 + fls(s - 1),
    }
}

fn fls(x: u32) -> u32 {
    31 - x.leading_zeros()
}

fn hashrot(mut lo: u32, mut hi: u32) -> u32 {
    lo ^= hi;
    hi = hi.rotate_left(14);
    lo = lo.wrapping_sub(hi);
    hi = hi.rotate_left(5);
    hi ^= lo;
    hi = hi.wrapping_sub(lo.rotate_left(13));
    hi
}
