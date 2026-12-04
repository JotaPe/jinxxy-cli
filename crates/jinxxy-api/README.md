# jinxxy-api

Use this blocking Rust client to call the Jinxxy Creator API without installing the CLI.
Pass your API key to `Api::new`. The library does not read or store credentials.

If your project is next to the `jinxxy-cli` checkout, add this line to its `Cargo.toml`:

```toml
[dependencies]
jinxxy-api = { path = "../jinxxy-cli/crates/jinxxy-api" }
```

This example reads the key from the environment and lists up to ten products:

```no_run
use jinxxy_api::{Api, endpoints::Collection};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = Api::new(&std::env::var("JINXXY_API_KEY")?)?;
    let request = Collection::Products.list().query([("limit", 10)])?;
    let products = api.execute(request)?;
    println!("{products}");
    Ok(())
}
```

The `endpoints` module has request builders for all 18 operations.
Use `Request::new` to supply your own HTTP method and path segments.
`Api::execute` returns a `serde_json::Value` on success and an error if the request fails.
