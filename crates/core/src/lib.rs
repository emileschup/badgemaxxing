//! Everything that doesn't touch the network or the DOM.
//!
//! * [`render`]: badge options -> SVG
//! * [`uri`]: the URL format (parsing requests on the server, building links in the browser)
//! * [`catalog`]: the built-in and community badge lists, and searching them
//! * [`ai`]: `/llms.txt` and the JSON form of badge links, for AI agents
//! * [`share`]: the Markdown / HTML / URL snippets people paste into a README
//!
//! The server uses `render` + `uri` and nothing else. The browser app (compiled to
//! WebAssembly) uses all of it, so previews, search and link building cost the
//! server nothing.

pub mod ai;
pub mod catalog;
mod effects;
pub mod levels;
pub mod logo;
pub mod logos;
pub mod render;
pub mod share;
pub mod trophies;
pub mod unique;
pub mod uri;

pub use render::{render, BadgeOpts, STYLES};
