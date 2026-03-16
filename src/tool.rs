use crate::session::ToolDefinition;
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// A registered tool handler: definition + async callback.
pub struct ToolHandler {
    pub definition: ToolDefinition,
    pub handler: Arc<dyn ToolCallback>,
}

impl Clone for ToolHandler {
    fn clone(&self) -> Self {
        Self {
            definition: self.definition.clone(),
            handler: Arc::clone(&self.handler),
        }
    }
}

/// Trait for tool callback functions.
/// Supports both sync and async handlers.
pub trait ToolCallback: Send + Sync {
    fn call(
        &self,
        args: Value,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Value>> + Send + '_>>;
}

/// Wrapper to make a sync closure implement ToolCallback
pub struct SyncToolCallback<F: Fn(Value) -> anyhow::Result<Value> + Send + Sync>(pub F);

impl<F: Fn(Value) -> anyhow::Result<Value> + Send + Sync> ToolCallback for SyncToolCallback<F> {
    fn call(
        &self,
        args: Value,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Value>> + Send + '_>> {
        let result = (self.0)(args);
        Box::pin(async move { result })
    }
}

/// Wrapper for async closures
pub struct AsyncToolCallback<F, Fut>(pub F)
where
    F: Fn(Value) -> Fut + Send + Sync,
    Fut: Future<Output = anyhow::Result<Value>> + Send;

impl<F, Fut> ToolCallback for AsyncToolCallback<F, Fut>
where
    F: Fn(Value) -> Fut + Send + Sync,
    Fut: Future<Output = anyhow::Result<Value>> + Send,
{
    fn call(
        &self,
        args: Value,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Value>> + Send + '_>> {
        Box::pin((self.0)(args))
    }
}
