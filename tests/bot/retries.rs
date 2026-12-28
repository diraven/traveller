use std::sync::atomic::{AtomicUsize, Ordering};

use traveller::discord::{call, refused, user_facing_message};
use twilight_model::id::Id;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

/// A Discord that answers its first `failures` requests with `status`.
async fn flaky(failures: usize, status: u16) -> (MockServer, twilight_http::Client) {
    let server = MockServer::start().await;
    let count = AtomicUsize::new(0);
    Mock::given(any())
        .respond_with(move |_: &Request| {
            if count.fetch_add(1, Ordering::Relaxed) < failures {
                ResponseTemplate::new(status)
                    .set_body_json(serde_json::json!({ "code": 0, "message": "Oops" }))
            } else {
                ResponseTemplate::new(204)
            }
        })
        .mount(&server)
        .await;
    let client = twilight_http::Client::builder()
        .proxy(server.address().to_string(), true)
        .ratelimiter(None)
        .build();
    (server, client)
}

#[tokio::test]
async fn repeats_a_request_discord_failed_to_answer() {
    let (server, client) = flaky(2, 502).await;
    call(|| client.create_ban(Id::new(1), Id::new(2)))
        .await
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn gives_up_in_the_end() {
    let (server, client) = flaky(usize::MAX, 500).await;
    let error = call(|| client.create_ban(Id::new(1), Id::new(2)))
        .await
        .unwrap_err();
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
    assert_eq!(refused(&error), None);
    assert_eq!(
        user_facing_message(&error),
        "Discord відповів помилкою 500."
    );
}

#[tokio::test]
async fn does_not_repeat_a_refused_request() {
    let (server, client) = flaky(usize::MAX, 403).await;
    let error = call(|| client.create_ban(Id::new(1), Id::new(2)))
        .await
        .unwrap_err();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    assert_eq!(refused(&error), Some(403));
}
