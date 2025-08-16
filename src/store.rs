use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct Entry {
    pub value: Vec<u8>,
    pub flags: u16,
    pub expire_at: Option<Instant>,
}

impl Entry {
    pub fn is_expired(&self) -> bool {
        match self.expire_at {
            None => false,
            Some(t) => Instant::now() >= t,
        }
    }
}

#[derive(Clone)]
pub struct Store(Arc<Mutex<HashMap<String, Entry>>>);

impl Store {
    pub fn new() -> Self {
        Store(Arc::new(Mutex::new(HashMap::new())))
    }

    pub fn get(&self, key: &str) -> Option<(u16, Vec<u8>)> {
        let mut map = self.0.lock().unwrap();
        if let Some(e) = map.get(key) {
            if e.is_expired() {
                map.remove(key);
                return None;
            }
            return Some((e.flags, e.value.clone()));
        }
        None
    }

    pub fn exists(&self, key: &str) -> bool {
        let mut map = self.0.lock().unwrap();
        if let Some(e) = map.get(key) {
            if e.is_expired() {
                map.remove(key);
                return false;
            }
            return true;
        }
        false
    }

    pub fn set(&self, key: String, flags: u16, expire_at: Option<Instant>, value: Vec<u8>) {
        let mut map = self.0.lock().unwrap();
        map.insert(key, Entry { value, flags, expire_at });
    }

    pub fn append(&self, key: &str, data: Vec<u8>) -> Option<()> {
        let mut map = self.0.lock().unwrap();
        match map.get_mut(key) {
            None => None,
            Some(e) => {
                if e.is_expired() { map.remove(key); return None; }
                e.value.extend_from_slice(&data);
                Some(())
            }
        }
    }

    pub fn prepend(&self, key: &str, data: Vec<u8>) -> Option<()> {
        let mut map = self.0.lock().unwrap();
        match map.get_mut(key) {
            None => None,
            Some(e) => {
                if e.is_expired() { map.remove(key); return None; }
                let mut newv = data;
                newv.extend_from_slice(&e.value);
                e.value = newv;
                Some(())
            }
        }
    }
}

