use serde::de::DeserializeOwned;
use serde_json::Value;

/// Trait for entities that can be stored and retrieved from the database.
pub trait Node: Sized + Send + DeserializeOwned {
    const KIND: &'static str;

    fn id(&self) -> u64;
    fn body(&self) -> Value;
}

/// Trait for creating new nodes without an id.
pub trait CreateNode: Sized + Send {
    const KIND: &'static str;

    fn body(&self) -> Value;
}
