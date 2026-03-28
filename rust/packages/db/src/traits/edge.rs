use serde_json::Value;
use super::Node;

/// Trait for relationships between two node types.
pub trait Edge<S: Node, T: Node>: Sized + Send {
    const KIND: &'static str;

    fn source_id(&self) -> u64;
    fn target_id(&self) -> u64;
    fn properties(&self) -> Value {
        Value::Object(Default::default())
    }
}
