mod store;

use store::{ReadStore, RocksDBStore, WriteStore};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Payload {
    id: u8,
    message: String,
    is_active: bool,
}

fn main() -> anyhow::Result<()> {
    let payload = Payload {
        id: 1,
        message: "Hello, world!".to_string(),
        is_active: true,
    };
    let state_store: RocksDBStore<&str, Payload> = RocksDBStore::new("state_store")?;

    state_store.put("payload", &payload)?;
    let payload = state_store.get("payload")?;

    println!("{payload:#?}");

    Ok(())
}
