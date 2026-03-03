// Multimedia buffer abstractions using Vec<u8>

use std::collections::HashMap;

/// A named buffer holding multimedia data.
#[derive(Clone)]
pub struct Buffer {
    pub name: String,
    pub data: Vec<u8>,
}

impl Buffer {
    pub fn new(name: String) -> Self {
        Buffer { name, data: Vec::new() }
    }

    pub fn with_data(name: String, data: Vec<u8>) -> Self {
        Buffer { name, data }
    }
}

/// Manages allocation and lifecycle of named buffers.
pub struct BufferPool {
    buffers: HashMap<String, Buffer>,
}

impl BufferPool {
    pub fn new() -> Self {
        BufferPool { buffers: HashMap::new() }
    }

    pub fn create(&mut self, name: String) -> String {
        self.buffers.insert(name.clone(), Buffer::new(name.clone()));
        name
    }

    pub fn get(&self, name: &str) -> Option<&Buffer> {
        self.buffers.get(name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Buffer> {
        self.buffers.get_mut(name)
    }

    pub fn set(&mut self, name: String, data: Vec<u8>) {
        self.buffers.insert(name.clone(), Buffer::with_data(name, data));
    }

    pub fn copy(&mut self, src: &str, dst: &str) -> Result<(), String> {
        if let Some(src_buf) = self.buffers.get(src) {
            let data = src_buf.data.clone();
            self.buffers.insert(dst.to_string(), Buffer::with_data(dst.to_string(), data));
            Ok(())
        } else {
            Err(format!("Buffer '{}' not found", src))
        }
    }

    pub fn all(&self) -> Vec<String> {
        self.buffers.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_creation() {
        let mut pool = BufferPool::new();
        pool.create("test".to_string());
        assert!(pool.get("test").is_some());
    }

    #[test]
    fn buffer_copy() {
        let mut pool = BufferPool::new();
        pool.set("src".to_string(), vec![1, 2, 3]);
        pool.copy("src", "dst").unwrap();
        assert_eq!(pool.get("dst").unwrap().data, vec![1, 2, 3]);
    }
}
