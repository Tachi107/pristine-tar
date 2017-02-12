
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Error, ErrorKind, Result};

trait Hasher {
    fn size(&self) -> u32;
    fn take(&mut self, u8, Option<u8>) -> u64;
}

#[derive(Debug)]
struct Buzhash {
    hash: u64,
    size: u32,
}

impl Buzhash {
    fn new(bytes: &[u8]) -> Buzhash {
        let mut hash = Buzhash { hash: 0, size: bytes.len() as u32 };
        for b in bytes {
            hash.take(*b, None);
        }
        hash
    }
}

impl Hasher for Buzhash {
    fn size(&self) -> u32 {
        return self.size
    }

    fn take(&mut self, next: u8, prev: Option<u8>) -> u64 {
        self.hash = self.hash.rotate_left(1);
        if let Some(p) = prev {
            self.hash ^= (p as u64).rotate_left(self.size);
        }
        self.hash ^= next as u64;
        self.hash
    }
}

fn hash_reader(f: &mut Read, size: usize) -> HashMap<u64, Vec<usize>> {
    let mut map: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut idx = 0;
    let mut buf = vec![0; size].into_boxed_slice();
    loop {
        match f.read_exact(&mut buf) {
            Ok(_) => {},
            Err(ref e) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(ref e) => panic!(e.to_string())
        }
        let hash = Buzhash::new(&buf[..]).hash;
        map.entry(hash).or_insert(vec![]).push(idx);
        idx += buf.len();
    }
    map
}

#[test]
fn same_blocks() {
    let mut bytes = "aaaa".as_bytes();
    let blocks = hash_reader(&mut bytes, 2);
    assert_eq!(blocks.len(), 1);
    for (hash, positions) in blocks.iter() {
        assert_eq!(&positions[..], [0, 2]);
    }
}

#[test]
fn different_blocks() {
    let mut bytes = "aabbaa".as_bytes();
    let blocks = hash_reader(&mut bytes, 2);
    assert_eq!(blocks.len(), 2);
    let mut groups = blocks.values().collect::<Vec<_>>();
    groups.sort_by(|a, b| a.len().cmp(&b.len()));
    assert_eq!(&groups[0][..], [2]);
    assert_eq!(&groups[1][..], [0, 4]);
}
