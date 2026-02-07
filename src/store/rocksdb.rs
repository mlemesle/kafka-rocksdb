use std::marker::PhantomData;

use crate::store::{ReadStore, ToKey, WriteStore};

pub struct RocksDBStore<K, V> {
    db: rocksdb::DB,
    _data: PhantomData<(K, V)>,
}

impl<K, V> RocksDBStore<K, V> {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let db = rocksdb::DB::open_default(path)?;
        Ok(Self {
            db,
            _data: PhantomData,
        })
    }
}

impl<'a, Key, Value> ReadStore<'a, Key, Value> for RocksDBStore<Key, Value>
where
    Key: ToKey,
    Value: serde::de::DeserializeOwned,
{
    fn get(&self, key: Key) -> anyhow::Result<Option<Value>> {
        self.db
            .get(key.as_bytes())
            .map_err(Into::into)
            .and_then(|value| {
                if let Some(value) = value {
                    serde_json::from_slice(&value).map_err(Into::into)
                } else {
                    Ok(None)
                }
            })
    }
}

impl<Key, Value> WriteStore<Key, Value> for RocksDBStore<Key, Value>
where
    Key: ToKey,
    Value: serde::Serialize,
{
    fn put(&self, key: Key, value: &Value) -> anyhow::Result<()> {
        let value_bytes = serde_json::to_vec(value)?;
        self.db
            .put(key.as_bytes(), &value_bytes)
            .map_err(Into::into)
    }
}
