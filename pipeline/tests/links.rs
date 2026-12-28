//! Asking a small fake of Wikipedia's API for links.

use std::{collections::BTreeSet, thread, time::Duration};

use tiny_http::{Response, Server};
use wikirecap_pipeline::{download::agent, links::Wikipedia};

/// Answers with the given bodies, one per request, and returns the requests it got.
fn serve(answers: Vec<(u16, &'static str)>) -> (Wikipedia, thread::JoinHandle<Vec<String>>) {
    let server = Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/w/api.php", server.server_addr());
    let requests = thread::spawn(move || {
        let mut requests = Vec::new();
        for (status, answer) in answers {
            let mut request = server.recv_timeout(Duration::from_secs(10)).unwrap().expect("another request");
            let mut body = String::new();
            request.as_reader().read_to_string(&mut body).unwrap();
            requests.push(body);
            request.respond(Response::from_string(answer).with_status_code(status)).unwrap();
        }
        requests
    });
    (Wikipedia { agent: agent(None), url, pause: Duration::ZERO }, requests)
}

fn titles(titles: &[&str]) -> BTreeSet<String> {
    titles.iter().map(|&title| title.to_owned()).collect()
}

#[test]
fn reads_an_answer_that_comes_in_parts() {
    let (wikipedia, requests) = serve(vec![
        (
            200,
            r#"{"continue": {"plcontinue": "7|0|Dog", "continue": "||"},
                "query": {"pages": [{"title": "Big Cat", "links": [{"title": "Café"}]}]}}"#,
        ),
        (
            200,
            r#"{"query": {"pages": [{"title": "Big Cat", "links": [{"title": "Small Dog"}]}, {"title": "Gone", "missing": true}]}}"#,
        ),
    ]);
    let links = wikipedia.links_between(&titles(&["Big_Cat", "Café", "Small_Dog", "Gone"])).unwrap();
    let expected = [("Big_Cat", "Café"), ("Big_Cat", "Small_Dog")];
    assert_eq!(links, expected.map(|(a, b)| (a.to_owned(), b.to_owned())).into());

    let requests = requests.join().unwrap();
    assert!(requests[0].contains("pltitles=Big+Cat%7CCaf%C3%A9%7CGone%7CSmall+Dog"), "{}", requests[0]);
    assert!(requests[1].contains("plcontinue=7%7C0%7CDog"), "{}", requests[1]);
}

#[test]
fn asks_for_every_pair_of_batches() {
    let (wikipedia, requests) = serve(vec![(200, r#"{"query": {"pages": []}}"#); 4]);
    let many = (0..60).map(|number| format!("Cat_{number:02}")).collect();
    wikipedia.links_between(&many).unwrap();
    let batch = |from: usize, to: usize| {
        (from..=to).map(|number| format!("Cat+{number:02}")).collect::<Vec<_>>().join("%7C")
    };
    let (one, two) = (batch(0, 49), batch(50, 59));
    let requests = requests.join().unwrap();
    assert_eq!(requests.len(), 4);
    for (request, (from, to)) in requests.iter().zip([(&one, &one), (&one, &two), (&two, &one), (&two, &two)])
    {
        assert!(request.ends_with(&format!("&titles={from}&pltitles={to}")), "{request}");
    }
}

#[test]
fn tries_again_when_the_server_is_busy() {
    let (wikipedia, requests) = serve(vec![(429, "busy"), (200, r#"{"query": {"pages": []}}"#)]);
    wikipedia.links_between(&titles(&["Cat"])).unwrap();
    assert_eq!(requests.join().unwrap().len(), 2);
}

#[test]
fn an_answer_without_pages_is_not_an_empty_result() {
    for (answer, cause) in [
        (r#"{"error": {"code": "toomanyvalues"}}"#, "toomanyvalues"),
        (r#"{"batchcomplete": true}"#, "the answer has no pages"),
    ] {
        let (wikipedia, _requests) = serve(vec![(200, answer)]);
        let error = wikipedia.links_between(&titles(&["Cat"])).unwrap_err();
        assert!(format!("{error:#}").contains(cause), "{error:#}");
    }
}

#[test]
fn an_answer_that_never_ends_is_given_up() {
    let mut answers = vec![(200, r#"{"continue": {"plcontinue": "1|0|Cat"}, "query": {"pages": []}}"#); 50];
    // Only a program that goes on gets this one, and stops with another error.
    answers.push((400, ""));
    let (wikipedia, _requests) = serve(answers);
    let error = wikipedia.links_between(&titles(&["Cat"])).unwrap_err();
    assert!(error.to_string().contains("always has one more part"), "{error}");
}
