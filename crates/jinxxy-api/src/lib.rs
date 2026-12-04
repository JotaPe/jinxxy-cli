#![doc = include_str!("../README.md")]

mod client;
pub mod endpoints;

pub use client::{Api, BASE_URL, Request, validate_key};
pub use ureq::http::Method;
