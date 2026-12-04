use httpmock::MockServer;
use jinxxy_api::{Api, endpoints::Collection};
use serde_json::json;

#[test]
fn caller_can_use_a_key_and_list_filtered_products_without_the_cli() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method("GET")
            .path("/v1/products")
            .query_param("search_query", "a+b & c")
            .header("x-api-key", "test-key");
        then.status(200).json_body(json!({ "results": [] }));
    });

    let api = Api::with_base_url("test-key", &server.url("/v1")).unwrap();
    let request = Collection::Products
        .list()
        .query([("search_query", "a+b & c")])
        .unwrap();
    assert_eq!(api.execute(request).unwrap(), json!({ "results": [] }));
    mock.assert_calls(1);
}
