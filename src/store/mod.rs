mod rocksdb;

pub use rocksdb::RocksDBStore;

pub trait ToKey {
    fn as_bytes(&self) -> &[u8];
}

impl ToKey for String {
    fn as_bytes(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl ToKey for &str {
    fn as_bytes(&self) -> &[u8] {
        str::as_bytes(self)
    }
}

pub trait ReadStore<'a, Key, Value>
where
    Key: ToKey,
    Value: serde::Deserialize<'a>,
{
    fn get(&self, key: Key) -> anyhow::Result<Option<Value>>;
}

pub trait WriteStore<Key, Value> {
    fn put(&self, key: Key, value: &Value) -> anyhow::Result<()>;
}
