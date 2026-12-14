//! Linux Factory core engine.
//!
//! recipe (TOML) → validate → resolve packages → render build context (mkosi + dotfiles)
//! → build (disk image, ISO) → VM or USB stick

pub mod api;
pub mod build;
pub mod catalog;
pub mod color;
pub mod dotfiles;
pub mod gallery;
pub mod gen;
pub mod host;
pub mod knobs;
pub mod media;
pub mod path;
pub mod recipe;
pub mod resolve;
pub mod secureboot;
pub mod stack;
pub mod texture;
pub mod usb;
pub mod validate;
pub mod vm;
pub mod wallpaper;
pub mod widgets;

pub use catalog::{Catalog, Lang};
pub use recipe::Recipe;
