//! Quadra's Markdown (specs/13, "Markdown"; what it reads is behaviour/21): the parser of
//! blocks and of the inlines in them, the outline of a document, and the view that shows
//! one. The parser is plain functions over text: a document that is not ours costs what its
//! length costs, and never more.

mod block;
mod html;
mod inline;
pub mod mermaid;
mod notes;
mod outline;
mod parse;
pub mod tex;
mod text;
mod view;

pub use block::{Alert, Align, Block, Kind, Nest};
pub use inline::{Span, parse_inline};
pub use outline::{Heading, anchor, anchored, block_at, outline, parse_shared, plain, plain_spans, words};
pub use parse::parse;
pub use text::emoji_named;
pub use view::{Find, Markdown, Place, markdown};
