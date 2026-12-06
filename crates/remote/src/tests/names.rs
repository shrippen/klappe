//! Names and paths that would leave the folder or the account.

use super::*;

/// A 207 answer that names `href` inside the listed folder `/dav/a/`.
fn listing_with(href: &str) -> (u16, Vec<u8>) {
    let xml = format!(
        r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>
</d:multistatus>"#
    );
    (207, xml.into_bytes())
}

/// A 207 answer with one plain file `ok.txt` beside `href` in the listed folder `/dav/a/`.
fn listing_beside(href: &str) -> (u16, Vec<u8>) {
    let xml = format!(
        r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/a/ok.txt</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>
<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>
</d:multistatus>"#
    );
    (207, xml.into_bytes())
}

/// One file someone named `Notizen: Dreh.txt` on the server must not stop every listing of
/// its folder (account check, folder picker, sync): it is left out, the others are listed.
#[test]
fn list_leaves_out_a_name_windows_reserves_and_keeps_the_rest() {
    let hrefs: [Answer; 4] = [
        |_| listing_beside("/dav/a/Notizen%3A%20Dreh.txt"),
        |_| listing_beside("/dav/a/Was%3F.txt"),
        |_| listing_beside("/dav/a/Entwurf."),
        |_| listing_beside("/dav/a/CON.txt"),
    ];

    for answer in hrefs {
        let server = serve(answer);

        let names: Vec<String> = client(&server)
            .list("a")
            .unwrap()
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();

        assert_eq!(names, vec!["ok.txt".to_string()]);
    }

    let server = serve(|_| listing_beside("/dav/a/Notizen%3A%20Dreh.txt"));
    let listing = client(&server).list_all("a").unwrap().unwrap();
    assert_eq!(listing.left_out, vec!["Notizen: Dreh.txt".to_string()]);
}

#[test]
fn list_leaves_out_names_that_leave_the_folder() {
    // Dot names, a separator hidden in one name, backslashes, a control character.
    let hrefs: [Answer; 6] = [
        |_| listing_with("/dav/a/%2E%2E"),
        |_| listing_with("/dav/a/%2e"),
        |_| listing_with("/dav/a/..%5C..%5Cevil.txt"),
        |_| listing_with("/dav/a/x%2Fy"),
        |_| listing_with("/dav/a/x%0Ay"),
        |_| listing_with("/dav/a/.."),
    ];

    for answer in hrefs {
        let server = serve(answer);

        let listed = client(&server).list("a").unwrap().unwrap();

        assert!(listed.is_empty(), "{listed:?}");
    }
}

#[test]
fn fetch_tree_leaves_out_names_that_leave_the_folder() {
    let server = serve(|_| listing_with("/dav/a/..%5Cevil.txt"));

    let fetched = client(&server).fetch_tree("a", |_| false).unwrap().unwrap();

    assert!(fetched.is_empty(), "{fetched:?}");
    assert_eq!(seen(&server).len(), 1, "nothing fetched after the listing");
}

#[test]
fn paths_that_leave_the_account_are_refused_unsent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in ["a/../../b", "..", "./a", "a\\b", "a/b\nc"] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(client.list(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(client.make_folder(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn list_reads_etag_size_and_date_and_asks_for_them() {
    let server = serve(|_| {
        let xml = r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/a/g1.yaml</d:href><d:propstat><d:prop><d:resourcetype/>
<d:getetag>&quot;abc123&quot;</d:getetag><d:getcontentlength>42</d:getcontentlength>
<d:getlastmodified>Tue, 15 Nov 1994 08:12:31 GMT</d:getlastmodified></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/a/g2.yaml</d:href><d:propstat><d:prop><d:resourcetype/><d:getetag/></d:prop></d:propstat></d:response>
</d:multistatus>"#;
        (207, xml.as_bytes().to_vec())
    });

    let entries = client(&server).list("a").unwrap().unwrap();

    assert_eq!(entries[0].etag, "\"abc123\"");
    assert_eq!(entries[0].size, Some(42));
    assert_eq!(entries[0].modified, "Tue, 15 Nov 1994 08:12:31 GMT");
    assert_eq!(entries[1].etag, "");
    assert_eq!(entries[1].size, None);
    assert_eq!(entries[1].modified, "");
    let body = String::from_utf8(seen(&server)[0].body.clone()).unwrap();
    for property in ["getetag", "getcontentlength", "getlastmodified"] {
        assert!(body.contains(property), "{property}");
    }
}

#[test]
fn put_returns_the_new_etag() {
    let server = serve_headed(|_| (201, vec![("ETag", "\"v2\"")], Vec::new()));

    let etag = client(&server).put("a.yaml", b"x", Condition::Any).unwrap();

    assert_eq!(etag, Some("\"v2\"".to_string()));
    assert_eq!(seen(&server)[0].header("if-match"), None);
    assert_eq!(seen(&server)[0].header("if-none-match"), None);
}

#[test]
fn put_without_etag_in_answer_gives_none() {
    let server = serve(|_| (204, Vec::new()));

    assert_eq!(
        client(&server).put("a.yaml", b"x", Condition::Any).unwrap(),
        None
    );
}

#[test]
fn put_if_match_and_if_new_send_their_condition() {
    let server = serve(|_| (204, Vec::new()));
    let client = client(&server);

    client
        .put("a.yaml", b"x", Condition::IfMatch("\"v1\"".into()))
        .unwrap();
    client.put("b.yaml", b"x", Condition::IfNew).unwrap();

    let all = seen(&server);
    assert_eq!(all[0].header("if-match"), Some("\"v1\""));
    assert_eq!(all[1].header("if-none-match"), Some("*"));
}

#[test]
fn put_of_a_changed_file_is_changed_not_status() {
    let server = serve(|_| (412, Vec::new()));
    let client = client(&server);

    let match_ = client.put("a.yaml", b"x", Condition::IfMatch("\"v1\"".into()));
    let new = client.put("a.yaml", b"x", Condition::IfNew);

    assert!(
        matches!(match_, Err(RemoteError::Changed { .. })),
        "{match_:?}"
    );
    assert!(matches!(new, Err(RemoteError::Changed { .. })), "{new:?}");
}

#[test]
fn delete_sends_if_match_and_takes_gone_as_done() {
    let server = serve(|r| match r.path.as_str() {
        "/dav/gone.yaml" => (404, Vec::new()),
        _ => (204, Vec::new()),
    });
    let client = client(&server);

    client.delete("a.yaml", Some("\"v1\"")).unwrap();
    client.delete("b.yaml", None).unwrap();
    client.delete("gone.yaml", None).unwrap();

    let all = seen(&server);
    assert_eq!(all[0].method, "DELETE");
    assert_eq!(all[0].path, "/dav/a.yaml");
    assert_eq!(all[0].header("if-match"), Some("\"v1\""));
    assert_eq!(all[1].header("if-match"), None);
}

#[test]
fn delete_of_a_changed_file_is_changed_and_others_are_status() {
    let changed = serve(|_| (412, Vec::new()));
    let broken = serve(|_| (500, Vec::new()));

    let first = client(&changed).delete("a.yaml", Some("\"v1\""));
    let second = client(&broken).delete("a.yaml", None);

    assert!(
        matches!(first, Err(RemoteError::Changed { .. })),
        "{first:?}"
    );
    assert!(matches!(
        second,
        Err(RemoteError::Status { status: 500, .. })
    ));
}

#[test]
fn address_user_info_is_in_no_error_and_no_debug() {
    let account = |url: &str| Account {
        url: url.into(),
        user: "anna".into(),
        password: "geheim".into(),
    };
    let (_, _, ca) = certificates();
    let http = account("http://anna:geheim@h.example/dav/");
    let https = account("https://anna:geheim@127.0.0.1:1/dav/");

    let refused = Client::new(&http, &ca, Trust::Roots).unwrap_err();
    let client = Client::new(&https, &ca, Trust::Roots).unwrap();
    let unreachable = client.get("x.yaml").unwrap_err();

    let printed =
        format!("{refused} {refused:?} {unreachable} {unreachable:?} {https:?} {client:?}");
    assert!(!printed.contains("geheim"), "{printed}");
    assert!(printed.contains("h.example"));
}

#[test]
fn list_leaves_out_names_that_leave_the_folder_on_windows() {
    let hrefs: [Answer; 8] = [
        |_| listing_with("/dav/a/C%3Aevil"),
        |_| listing_with("/dav/a/x.txt%3Aads"),
        |_| listing_with("/dav/a/CON"),
        |_| listing_with("/dav/a/nul.txt"),
        |_| listing_with("/dav/a/LPT9.yaml"),
        |_| listing_with("/dav/a/x."),
        |_| listing_with("/dav/a/x%20"),
        |_| listing_with("/dav/a/x%3Ay%2A"),
    ];

    for answer in hrefs {
        let server = serve(answer);

        let listed = client(&server).list("a").unwrap().unwrap();

        assert!(listed.is_empty(), "{listed:?}");
    }
}

#[test]
fn list_leaves_out_wildcards_but_not_lookalikes() {
    let bad: [Answer; 5] = [
        |_| listing_with("/dav/a/x%2Ay"),
        |_| listing_with("/dav/a/x%3Cy"),
        |_| listing_with("/dav/a/x%22y"),
        |_| listing_with("/dav/a/x%7Cy"),
        |_| listing_with("/dav/a/x%3Fy"),
    ];
    for answer in bad {
        let server = serve(answer);

        let listed = client(&server).list("a").unwrap().unwrap();

        assert!(listed.is_empty(), "{listed:?}");
    }

    let server = serve(|_| listing_with("/dav/a/console.yaml"));

    assert!(client(&server).list("a").is_ok());
}

#[test]
fn windows_paths_are_refused_unsent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in [
        "C:evil",
        "a/x.txt:ads",
        "CON",
        "a/aux.yaml",
        "a/COM1",
        "a/x.",
        "a/x ",
    ] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn files_need_a_name_and_no_trailing_slash() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in ["", "/", "a/", "//"] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(
                client.put(path, b"x", Condition::Any),
                Err(RemoteError::Path(_))
            ),
            "{path:?}"
        );
        assert!(
            matches!(client.delete(path, None), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn list_refuses_bytes_that_are_not_utf8() {
    // An overlong `..` that a lossy decoding would turn into replacement characters.
    let server = serve(|_| listing_with("/dav/a/%C0%AE%C0%AE"));

    let result = client(&server).list("a");

    assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
}

/// Names `ntpath.isreserved` calls reserved, and two it does not.
const DEVICE_NAMES: [&str; 7] = [
    "CON .txt",
    "nul .yaml",
    "AUX  .x",
    "COM\u{b9}",
    "lpt\u{b2}.txt",
    "CONIN$",
    "conout$.log",
];

#[test]
fn device_names_are_refused_unsent_and_plain_ones_sent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for name in DEVICE_NAMES {
        let path = format!("a/{name}");
        assert!(
            matches!(client.get(&path), Err(RemoteError::Path(_))),
            "{name:?}"
        );
    }
    assert!(seen(&server).is_empty());

    client.get("console.yaml").unwrap();
    client.get("Szene 1.yaml").unwrap();
    assert_eq!(seen(&server).len(), 2);
}

#[test]
fn listed_device_names_are_left_out_and_plain_ones_listed() {
    let hrefs: [Answer; 7] = [
        |_| listing_with("/dav/a/CON%20.txt"),
        |_| listing_with("/dav/a/nul%20.yaml"),
        |_| listing_with("/dav/a/AUX%20%20.x"),
        |_| listing_with("/dav/a/COM%C2%B9"),
        |_| listing_with("/dav/a/lpt%C2%B2.txt"),
        |_| listing_with("/dav/a/CONIN$"),
        |_| listing_with("/dav/a/conout$.log"),
    ];
    for answer in hrefs {
        let server = serve(answer);

        let listed = client(&server).list("a").unwrap().unwrap();

        assert!(listed.is_empty(), "{listed:?}");
    }

    let server = serve(|_| listing_with("/dav/a/Szene%201.yaml"));

    assert_eq!(
        client(&server).list("a").unwrap().unwrap()[0].name,
        "Szene 1.yaml"
    );
}

#[test]
fn wildcards_are_refused_unsent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for name in ["x?y.yaml", "x\"y", "a*b", "a<b", "a>b", "a|b"] {
        let path = format!("a/{name}");
        assert!(
            matches!(client.get(&path), Err(RemoteError::Path(_))),
            "{name:?}"
        );
    }
    assert!(seen(&server).is_empty());
}
