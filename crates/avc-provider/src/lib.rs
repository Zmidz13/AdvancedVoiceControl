//! Optional, OpenAI-compatible structured-intent provider.
mod openai_compatible;
pub use openai_compatible::{OpenAiCompatibleProvider, ProviderConfig};

pub use openai_compatible::valid_endpoint;
