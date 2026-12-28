//! `kb compile`, `kb sign`, `kb verify`, `kb keygen`: determinism, the signature policy, tamper,
//! rollback and expiry.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use kb::verify::{self, Failure, Keys, Request, Role};

const NOW: i64 = CREATED + 86_400; // a day after the bundle was made

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap()
}

fn request<'a>(manifest: &'a Path, keys: &'a Keys) -> Request<'a> {
    Request {
        manifest,
        signature: None,
        keys,
        channel: None,
        now: NOW,
        min_release: None,
        bundle: None,
        unpacked: None,
        limits: kb::bundle::Limits::default(),
        allow_test: false,
    }
}

/// A compiled and dev-signed edge release of the valid base; returns (out dir, manifest, trusted keys).
fn signed_edge(name: &str) -> (PathBuf, PathBuf, Keys) {
    let tmp = temp_dir(name);
    let out = tmp.join("out");
    let c = compile(&base_copy(&format!("{name}-src")), "edge", &out, 7);
    let (sk, pk) = throwaway_key(&tmp.join("keys"), "dev-test");
    verify::sign_manifest(&c.manifest_path, &sk, Role::Dev).unwrap();
    let mut keys = Keys::default();
    keys.add(Role::Dev, pk);
    (out, c.manifest_path, keys)
}

#[test]
fn compile_is_deterministic() {
    let src = base_copy("det-src");
    let a = temp_dir("det-a");
    let b = temp_dir("det-b");
    let ca = compile(&src, "edge", &a, 7);
    let cb = compile(&src, "edge", &b, 7);
    for name in ["kb-1-edge-7.tar.zst", "manifest.json", "latest.json"] {
        assert_eq!(
            read(&a.join(name)),
            read(&b.join(name)),
            "{name} differs between two compiles"
        );
    }
    assert_eq!(ca.manifest_sha256, cb.manifest_sha256);
    // CRLF sources give the same bytes: line endings are normalised.
    let crlf = base_copy("det-crlf");
    convert_to_crlf(&crlf);
    let c = temp_dir("det-c");
    compile(&crlf, "edge", &c, 7);
    for name in ["kb-1-edge-7.tar.zst", "manifest.json", "latest.json"] {
        assert_eq!(
            read(&a.join(name)),
            read(&c.join(name)),
            "{name} depends on line endings"
        );
    }
    // No host path leaks into the outputs.
    let manifest = String::from_utf8(read(&a.join("manifest.json"))).unwrap();
    assert!(!manifest.contains(&src.display().to_string()));
    assert!(!manifest.contains("kb-test-"));
}

fn convert_to_crlf(dir: &Path) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            convert_to_crlf(&e.path());
        } else {
            // A binary file (a recording, an image) is not text and has no line ends.
            let Ok(t) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            std::fs::write(e.path(), t.replace('\n', "\r\n")).unwrap();
        }
    }
}

#[test]
fn compiled_bundle_has_the_indices_and_the_manifest_shape() {
    let out = temp_dir("shape");
    let src = base_copy("shape-src");
    let c = compile(&src, "stable", &out, 12);
    let m: serde_json::Value = serde_json::from_slice(&read(&c.manifest_path)).unwrap();
    assert_eq!(m["channel"], "stable");
    assert_eq!(m["release"], 12);
    assert_eq!(m["created"], "2026-11-12T09:00:00Z");
    assert_eq!(
        m["expires"], "2027-02-10T09:00:00Z",
        "stable expires after 90 days"
    );
    assert_eq!(m["signatures"]["policy"], "maintainer-and-ci");
    assert_eq!(
        m["hosts"],
        serde_json::json!(["example.org", "objects.example.org", "registry.example.org"])
    );
    let files: Vec<&str> = m["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    for idx in [
        "articles",
        "recipes",
        "models",
        "artifacts",
        "classes",
        "policy",
        "services",
        "adapters",
        "bench",
        "scan",
        "providers",
        "brains",
        "prompts",
        "results",
    ] {
        assert!(
            files.contains(&format!("index/{idx}.json").as_str()),
            "missing index/{idx}.json"
        );
    }
    assert!(files.contains(&"files/engines/example/proof/one-token.json"));
    // A form's part sent from a file is shipped once, byte for byte (K07, D-K07-41).
    assert!(files.contains(&"files/engines/media/proof/prompt.txt"));
    let archive = read(&c.bundle_path);
    let unpacked = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let recipes: serde_json::Value =
        serde_json::from_slice(&unpacked["index/recipes.json"]).unwrap();
    let serve = recipes["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["recipe"]["id"] == "engine.example/serve")
        .unwrap();
    assert_eq!(serve["safety"], "S1");
    assert_eq!(
        serve["recipe"]["variants"][0]["verify"][1]["request"]["body_ref"],
        "files/engines/example/proof/one-token.json"
    );
    assert_eq!(
        unpacked["files/engines/media/proof/prompt.txt"],
        std::fs::read(src.join("engines/media/proof/prompt.txt")).unwrap()
    );
    let media_serve = recipes["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["recipe"]["id"] == "engine.media/serve")
        .unwrap();
    let image = media_serve["recipe"]["variants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == "image")
        .unwrap();
    assert_eq!(
        image["verify"][0]["request"]["multipart"]["prompt"],
        serde_json::json!({ "text_ref": "files/engines/media/proof/prompt.txt" })
    );
    // A service definition is listed with the article it sits beside: an engine's, and a
    // runtime's under the same key, which an older reader knows by that name.
    let services: serde_json::Value =
        serde_json::from_slice(&unpacked["index/services.json"]).unwrap();
    let owners: Vec<(&str, &str)> = services["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["service"]["id"].as_str().unwrap(),
                s["engine"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        owners,
        [
            ("example-runtime-server", "runtime.example-runtime"),
            ("example-server", "engine.example"),
            // An engine of several slots: one definition per slot, three of them under
            // services/ (K07, D-K07-8, A-K07-4).
            ("media-embeddings", "engine.media"),
            ("media-image", "engine.media"),
            ("media-stt", "engine.media"),
            ("media-video", "engine.media"),
        ]
    );
    // The shapes of every model type travel as written (K07, A-K07-4).
    let read_index = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&unpacked[&format!("index/{name}.json")]).unwrap()
    };
    let adapters = read_index("adapters");
    let media = adapters["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["engine"] == "engine.media")
        .unwrap();
    assert_eq!(media["adapter"]["jobs"]["status"], "/media/v1/jobs/{id}");
    assert_eq!(
        media["adapter"]["media_parts"]["audio_transcriptions"]["audio_to_wav_16k"],
        "file"
    );
    let models = read_index("models");
    let image = models["models"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "model.media-image")
        .unwrap();
    assert_eq!(image["artifacts"][0]["parts"][0]["role"], "vae");
    assert_eq!(image["serving"]["pixels"], 262_144);
    let policy = read_index("policy");
    assert_eq!(policy["residency"]["rules"][1]["id"], "small");
    let engine_service = &services["items"][1]["service"];
    assert_eq!(engine_service["api"]["auth"], "bearer");
    assert_eq!(
        engine_service["proof"][0]["http"]["body_ref"],
        "files/engines/example/proof/one-token.json"
    );
    let stt = services["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["service"]["id"] == "media-stt")
        .unwrap();
    assert_eq!(
        stt["service"]["proof"][0]["http"]["multipart"]["prompt"],
        serde_json::json!({ "text_ref": "files/engines/media/proof/prompt.txt" })
    );
    let articles: serde_json::Value =
        serde_json::from_slice(&unpacked["index/articles.json"]).unwrap();
    let engine = articles["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == "engine.example")
        .unwrap();
    assert_eq!(engine["sections"][0]["heading"], "When to use");
    assert!(engine["sections"][0]["tokens"].as_u64().unwrap() > 0);
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    assert_eq!(results["rows_total"], 1);
    // One median per test of the row: prompt processing, generation and the load.
    assert_eq!(results["exact"].as_array().unwrap().len(), 3);
    // The prior table reaches the index as written and in the order of its file, not sorted by
    // id: for one coefficient the first row that applies is the prior.
    let priors: Vec<&str> = results["priors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        priors,
        [
            "prior.example-card.pp",
            "prior.example-card.achieved",
            "prior.example-unified.fraction",
            "prior.example-ram.fraction",
            "prior.example-moe.factor",
            "prior.example-card.rated.fraction",
        ]
    );
    // A fraction may be taken of the rated bandwidth the cards table gives a card (K14,
    // D-K14-14), behind the term that keeps the row silent where that fact is not stated.
    let rated = &results["priors"][5];
    assert_eq!(rated["of"], "summary.best_device_rated_bandwidth_gbps");
    assert_eq!(
        rated["when"]["all"][1],
        serde_json::json!({ "fact": "summary.best_device_rated_bandwidth_gbps", "exists": true })
    );
    let card = &results["priors"][1];
    assert_eq!(card["coefficient"], "achieved_gbps");
    assert_eq!(card["pool"], "vram");
    assert_eq!(card["backends"], serde_json::json!(["vulkan"]));
    assert_eq!(
        (&card["value"], &card["low"], &card["high"], &card["rows"]),
        (
            &serde_json::json!(100),
            &serde_json::json!(60),
            &serde_json::json!(140),
            &serde_json::json!(6)
        )
    );
    assert_eq!(card["basis"], "derived");
    assert_eq!(card["sources"][0]["url"], "https://example.org/benchmarks");
    assert_eq!(
        results["priors"][2]["of"],
        "memory.theoretical_bandwidth_gbps"
    );
    assert_eq!(results["priors"][3]["basis"], "proposal");
    // The ladder travels with the floors it orders.
    let policy: serde_json::Value = serde_json::from_slice(&unpacked["index/policy.json"]).unwrap();
    assert_eq!(
        policy["intents"]["quant_ladder"],
        serde_json::json!(["Q8_0", "Q4_K_M", "Q3_K_M"])
    );
    // The labels of how full a plan is reach the index in their order (K14, D-K14-22).
    assert_eq!(
        policy["thresholds"]["fill_labels"],
        serde_json::json!([
            { "id": "room", "below": 0.7 },
            { "id": "snug", "below": 0.9 },
            { "id": "tight" }
        ])
    );
}

/// A knowledge base that ships no prior table and no ladder compiles exactly as it did before
/// either existed: an empty `priors` list and a policy with no `quant_ladder`. A Fire that knows
/// nothing of them reads both bundles alike.
#[test]
fn a_tree_without_priors_or_ladder_still_compiles() {
    let tree = base_copy("no-priors");
    std::fs::remove_file(tree.join("results").join("priors.yaml")).unwrap();
    std::fs::remove_file(tree.join("policy").join("intents.yaml")).unwrap();
    let out = temp_dir("no-priors-out");
    let c = compile(&tree, "edge", &out, 1);
    let archive = read(&c.bundle_path);
    let unpacked = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    assert_eq!(results["priors"], serde_json::json!([]));
    let policy: serde_json::Value = serde_json::from_slice(&unpacked["index/policy.json"]).unwrap();
    assert!(policy["intents"].is_null());
}

/// The rated bandwidth per card (K14, D-K14-11) is in the classes index as the table states it,
/// row for row and in the table's order; the table's own file is not shipped. A knowledge base
/// with no table compiles to an empty list, so a reader finds the member either way.
#[test]
fn the_cards_table_is_in_the_classes_index_as_written() {
    let c = compile(&base_copy("cards"), "edge", &temp_dir("cards-out"), 1);
    let unpacked =
        kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
    let classes: serde_json::Value =
        serde_json::from_slice(&unpacked["index/classes.json"]).unwrap();
    let cards = classes["cards"].as_array().unwrap();
    let names: Vec<&str> = cards.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "Example Card 16",
            "Example Card 8",
            "Example Card 12",
            "Example Card 16 Mobile"
        ]
    );
    assert_eq!(
        cards[1]["pci"],
        serde_json::json!({ "vendor_id": "ffff", "device_ids": ["0003"] })
    );
    assert_eq!(
        cards[1]["vram_gib"],
        serde_json::json!({ "min": 7, "max": 9 })
    );
    assert_eq!(cards[1]["rated_bandwidth_gbps"], 224);
    assert_eq!(cards[3]["form"], "laptop");
    assert!(
        !unpacked.keys().any(|k| k.ends_with("cards.yaml")),
        "the table is shipped as an index only"
    );

    let bare = base_copy("no-cards");
    std::fs::remove_file(bare.join("classes").join("cards.yaml")).unwrap();
    let c = compile(&bare, "edge", &temp_dir("no-cards-out"), 1);
    let unpacked =
        kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
    let classes: serde_json::Value =
        serde_json::from_slice(&unpacked["index/classes.json"]).unwrap();
    assert_eq!(classes["cards"], serde_json::json!([]));
}

#[test]
fn sign_then_verify_and_extract() {
    let (out, manifest, keys) = signed_edge("ok");
    let v = verify::verify(&request(&manifest, &keys)).unwrap();
    assert_eq!(
        (v.channel.as_str(), v.release, v.roles.as_slice()),
        ("edge", 7, &[Role::Dev][..])
    );
    let dir = out.join("extracted");
    kb::bundle::extract(&v.files, &dir).unwrap();
    assert!(dir.join("index/articles.json").is_file());
    // The unpacked tree verifies too.
    let mut req = request(&manifest, &keys);
    req.unpacked = Some(&dir);
    verify::verify(&req).unwrap();
}

/// The signature file is standard minisign: an independent implementation verifies it.
#[test]
fn signatures_verify_with_an_independent_minisign_implementation() {
    let tmp = temp_dir("interop");
    let c = compile(&base_copy("interop-src"), "edge", &tmp.join("out"), 3);
    let g = kb::keygen::generate(&tmp.join("keys"), Some("dev-x"), false).unwrap();
    let sk =
        kb::minisign::SecretKey::parse(&std::fs::read_to_string(&g.secret_path).unwrap()).unwrap();
    verify::sign_manifest(&c.manifest_path, &sk, Role::Dev).unwrap();
    let pk = minisign_verify::PublicKey::from_file(&g.public_path).unwrap();
    let sig = minisign_verify::Signature::from_file(verify::sig_path(&c.manifest_path)).unwrap();
    pk.verify(&read(&c.manifest_path), &sig, false).unwrap();
    assert!(sig.trusted_comment().contains("channel:edge"));
}

#[test]
fn tampered_bundle_fails() {
    let (out, manifest, keys) = signed_edge("tamper-archive");
    let bundle = out.join("kb-1-edge-7.tar.zst");
    let mut bytes = read(&bundle);
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0x01;
    std::fs::write(&bundle, bytes).unwrap();
    let err = verify::verify(&request(&manifest, &keys)).unwrap_err();
    assert_eq!(err.code(), "BUNDLE_HASH_MISMATCH", "{err}");
}

#[test]
fn tampered_file_in_the_unpacked_bundle_fails() {
    let (out, manifest, keys) = signed_edge("tamper-file");
    let v = verify::verify(&request(&manifest, &keys)).unwrap();
    let dir = out.join("unpacked");
    kb::bundle::extract(&v.files, &dir).unwrap();
    let target = dir.join("index").join("recipes.json");
    let mut bytes = read(&target);
    bytes[10] ^= 0x01;
    std::fs::write(&target, bytes).unwrap();
    let mut req = request(&manifest, &keys);
    req.unpacked = Some(&dir);
    let err = verify::verify(&req).unwrap_err();
    assert_eq!(err, Failure::FileMismatch("index/recipes.json".into()));
    // An extra file is refused as well.
    std::fs::write(&target, &v.files["index/recipes.json"]).unwrap();
    std::fs::write(dir.join("index").join("extra.json"), b"{}").unwrap();
    assert_eq!(verify::verify(&req).unwrap_err().code(), "UNLISTED_FILE");
}

#[test]
fn tampered_manifest_fails_the_signature() {
    let (_out, manifest, keys) = signed_edge("tamper-manifest");
    let text = String::from_utf8(read(&manifest)).unwrap();
    std::fs::write(&manifest, text.replace("\"release\": 7", "\"release\": 9")).unwrap();
    assert_eq!(
        verify::verify(&request(&manifest, &keys))
            .unwrap_err()
            .code(),
        "BAD_SIGNATURE"
    );
}

#[test]
fn rollback_is_refused() {
    let (_out, manifest, keys) = signed_edge("rollback");
    let mut req = request(&manifest, &keys);
    req.min_release = Some(7);
    verify::verify(&req).unwrap();
    req.min_release = Some(8);
    assert_eq!(
        verify::verify(&req).unwrap_err(),
        Failure::Rollback {
            release: 7,
            floor: 8
        }
    );
}

#[test]
fn expiry_is_enforced() {
    let (_out, manifest, keys) = signed_edge("expiry");
    let mut req = request(&manifest, &keys);
    req.now = CREATED + 14 * 86_400 - 1;
    verify::verify(&req).unwrap();
    req.now = CREATED + 14 * 86_400;
    assert_eq!(verify::verify(&req).unwrap_err().code(), "EXPIRED");
    req.now = CREATED - 3 * 86_400;
    assert_eq!(verify::verify(&req).unwrap_err().code(), "NOT_YET_VALID");
}

#[test]
fn signature_policy_per_channel() {
    let tmp = temp_dir("policy");
    let keys_dir = tmp.join("keys");
    let (dev, dev_pk) = throwaway_key(&keys_dir, "dev-a");
    let (maint, maint_pk) = throwaway_key(&keys_dir, "maintainer-a");
    let (ci, ci_pk) = throwaway_key(&keys_dir, "ci-a");
    let mut all = Keys::default();
    all.add(Role::Dev, dev_pk.clone());
    all.add(Role::Maintainer, maint_pk);
    all.add(Role::Ci, ci_pk);

    // beta: a development key may not sign; ci alone is not enough; ci + maintainer is.
    let beta = compile(&base_copy("policy-beta"), "beta", &tmp.join("beta"), 5);
    let err = verify::sign_manifest(&beta.manifest_path, &dev, Role::Dev).unwrap_err();
    assert!(err.contains("may not sign"), "{err}");
    verify::sign_manifest(&beta.manifest_path, &ci, Role::Ci).unwrap();
    let e = verify::verify(&request(&beta.manifest_path, &all)).unwrap_err();
    assert_eq!(e.code(), "SIGNATURE_POLICY_NOT_MET", "{e}");
    verify::sign_manifest(&beta.manifest_path, &maint, Role::Maintainer).unwrap();
    let v = verify::verify(&request(&beta.manifest_path, &all)).unwrap();
    assert_eq!(v.roles, vec![Role::Maintainer, Role::Ci]);
    // Re-signing replaces the role's block instead of adding a second one.
    verify::sign_manifest(&beta.manifest_path, &ci, Role::Ci).unwrap();
    let blocks = kb::minisign::parse_blocks(
        &std::fs::read_to_string(verify::sig_path(&beta.manifest_path)).unwrap(),
    )
    .unwrap();
    assert_eq!(blocks.len(), 2);

    // edge: ci alone is not enough either; the dev key alone is.
    let edge = compile(&base_copy("policy-edge"), "edge", &tmp.join("edge"), 5);
    verify::sign_manifest(&edge.manifest_path, &ci, Role::Ci).unwrap();
    assert_eq!(
        verify::verify(&request(&edge.manifest_path, &all))
            .unwrap_err()
            .code(),
        "SIGNATURE_POLICY_NOT_MET"
    );
    verify::sign_manifest(&edge.manifest_path, &dev, Role::Dev).unwrap();
    verify::verify(&request(&edge.manifest_path, &all)).unwrap();

    // A key trusted under another role than it signed as is refused.
    let mut wrong = Keys::default();
    wrong.add(Role::Maintainer, dev_pk);
    let e = verify::verify(&request(&edge.manifest_path, &wrong)).unwrap_err();
    assert_eq!(e.code(), "ROLE_MISMATCH", "{e}");

    // An unknown key and a channel mismatch.
    let (_, other_pk) = throwaway_key(&keys_dir, "dev-other");
    let mut unknown = Keys::default();
    unknown.add(Role::Dev, other_pk);
    assert_eq!(
        verify::verify(&request(&edge.manifest_path, &unknown))
            .unwrap_err()
            .code(),
        "UNKNOWN_KEY"
    );
    let mut req = request(&edge.manifest_path, &all);
    req.channel = Some("stable");
    assert_eq!(verify::verify(&req).unwrap_err().code(), "CHANNEL_MISMATCH");

    // Keys from a directory are bound to their role by file name.
    let from_dir = Keys::from_dir(&keys_dir).unwrap();
    assert_eq!(from_dir.keys.len(), 4);
}

#[test]
fn keygen_refuses_the_work_tree_and_never_overwrites() {
    let dir = temp_dir("keygen");
    for linked in [false, true] {
        let tree = dir.join(if linked { "linked" } else { "checkout" });
        std::fs::create_dir(&tree).unwrap();
        if linked {
            std::fs::write(tree.join(".git"), "gitdir: ../metadata\n").unwrap();
        } else {
            std::fs::create_dir(tree.join(".git")).unwrap();
        }
        let inside = tree.join("missing/keys");
        let err = kb::keygen::generate(&inside, Some("k"), false)
            .err()
            .unwrap();
        assert!(err.contains("git work tree"), "{err}");
        assert!(!inside.exists());
    }
    kb::keygen::generate(&dir, Some("k"), false).unwrap();
    assert!(kb::keygen::generate(&dir, Some("k"), false).is_err());
}

#[cfg(unix)]
#[test]
fn keygen_refuses_a_link_into_a_work_tree_and_an_uninspectable_destination() {
    let dir = temp_dir("keygen-link");
    let tree = dir.join("checkout");
    std::fs::create_dir_all(tree.join(".git")).unwrap();
    std::fs::create_dir(tree.join("subdir")).unwrap();
    std::os::unix::fs::symlink(tree.join("subdir"), dir.join("link")).unwrap();
    let inside = dir.join("link/missing/keys");
    assert!(kb::keygen::generate(&inside, Some("k"), false).is_err());
    assert!(!inside.exists());

    // The link only resolves after the first missing directory has been created.
    let indirect = dir.join("new/../link/keys");
    assert!(kb::keygen::generate(&indirect, Some("k"), false).is_err());
    assert!(!tree.join("subdir/keys/k.key").exists());
    assert!(!tree.join("subdir/keys/k.pub").exists());

    std::os::unix::fs::symlink("missing", dir.join("dangling")).unwrap();
    let err = kb::keygen::generate(&dir.join("dangling/keys"), Some("k"), false)
        .err()
        .unwrap();
    assert!(err.contains("cannot check"), "{err}");
}

#[test]
fn invalid_sources_are_not_compiled() {
    let case = invalid_case("exit-unknown-step-kind");
    let out = temp_dir("refuse");
    let opts = kb::compile::Options {
        root: case.tree.clone(),
        channel: "edge".into(),
        out: out.clone(),
        release: Some(1),
        commit: Some(COMMIT.into()),
        source_date_epoch: Some(CREATED),
        validate: kb::checks::Options {
            today: Some(today()),
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(matches!(
        kb::compile::compile(&opts),
        Err(kb::compile::Error::Invalid(_))
    ));
    assert!(!out.join("manifest.json").exists());
}

/// The real repository compiles into a valid bundle that signs and verifies. Beside the indices
/// it ships the files something refers to and the signed local setup definition.
#[test]
fn the_real_repository_compiles_signs_and_verifies() {
    let tmp = temp_dir("real");
    let c = compile_real(&repo_root(), "edge", &tmp.join("out"), 1);
    let (sk, pk) = throwaway_key(&tmp.join("keys"), "dev-real");
    verify::sign_manifest(&c.manifest_path, &sk, Role::Dev).unwrap();
    let mut keys = Keys::default();
    keys.add(Role::Dev, pk);
    let v = verify::verify(&request(&c.manifest_path, &keys)).unwrap();
    assert_eq!(v.release, 1);
    let live: serde_json::Value =
        serde_json::from_str(include_str!("../../brains/live.json")).unwrap();
    assert_eq!(
        v.files["files/brains/live.json"],
        kb::util::canonical_json(&live).as_bytes(),
        "the signed launch definition must match the validated source"
    );
    // K21 D-K21-5. Test the shipped template, including the diagnostic and
    // planner's budget field. Model behavior belongs to Fire's evaluation.
    let prompts: serde_json::Value =
        serde_json::from_slice(&v.files["index/prompts.json"]).unwrap();
    let plan = prompts["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["meta"]["id"] == "prompt.plan")
        .unwrap();
    let text = plan["text"].as_str().unwrap();
    for token in [
        "`check`",
        "`propose_slot`",
        "`spare_bytes_per_device`",
        "`ask_user`",
        "`none_fits`",
        "`note`",
    ] {
        assert!(text.contains(token), "PLAN contract is missing {token}");
    }
    for field in plan["meta"]["placeholders"].as_array().unwrap() {
        let token = format!("{{{{{}}}}}", field.as_str().unwrap());
        assert_eq!(text.matches(&token).count(), 1, "{token} must appear once");
    }
    for shipped in [
        "files/engines/llama-cpp/proof/one-turn.json",
        "files/bench/prompts/text-default.txt",
    ] {
        assert!(v.files.contains_key(shipped), "{shipped} is not shipped");
    }
    assert!(
        v.files
            .keys()
            .all(|k| k.starts_with("index/") || k.starts_with("files/")),
        "a bundle holds indices and referenced files only"
    );
    // Every file a tuning knob's check sends is shipped under exactly the path the knob names:
    // the lookup Fire makes before it tries the knob (K-59).
    let articles: serde_json::Value =
        serde_json::from_slice(&v.files["index/articles.json"]).unwrap();
    let mut named = 0;
    for a in articles["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["type"] == "tuning")
    {
        for knob in a["meta"]["knobs"].as_array().into_iter().flatten() {
            for p in knob["check"].as_array().into_iter().flatten() {
                if let Some(b) = p["http"]["body_ref"].as_str() {
                    named += 1;
                    assert!(
                        v.files.contains_key(b),
                        "{}: a knob's check names `{b}`, which the release does not ship under that path",
                        a["id"]
                    );
                }
            }
        }
    }
    assert!(
        named > 0,
        "no tuning knob of the repository names a check's file"
    );
}

/// A knob's check names its file from the engine's folder, as a service proof does. The release
/// ships that file and the knob names it by its path in the bundle, so the lookup Fire makes —
/// the knob's `body_ref` among the files the manifest lists — finds it (K-59; Fire's F06
/// D-F06-109). The file here is named by the knob alone, so it is shipped because of the knob.
#[test]
fn a_knob_check_names_its_file_by_its_path_in_the_bundle() {
    let out = temp_dir("knob-check");
    let src = base_copy("knob-check-src");
    let body = br#"{"messages":[{"role":"user","content":"Reply with one word."}],"max_tokens":4}"#;
    std::fs::write(src.join("engines/example/proof/knob-check.json"), body).unwrap();
    let tuning = std::fs::read_to_string(src.join("tuning/example.md")).unwrap();
    let base = "answer: same, memory: none }";
    assert!(tuning.contains(base), "the base's tuning knob changed");
    let tuning = tuning.replace(
        base,
        r#"answer: may_change, memory: none, check: [{ http: { method: POST, path: /v1/chat/completions, body_ref: proof/knob-check.json }, expect: { status: 200, json: { path: "choices[0].message.content", non_empty: true } }, timeout_s: 120 }] }"#,
    );
    std::fs::write(src.join("tuning/example.md"), tuning).unwrap();
    let c = compile(&src, "edge", &out, 3);

    let unpacked =
        kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
    let articles: serde_json::Value =
        serde_json::from_slice(&unpacked["index/articles.json"]).unwrap();
    let knob = &articles["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == "tuning.example")
        .unwrap()["meta"]["knobs"][0];
    let named = knob["check"][0]["http"]["body_ref"].as_str().unwrap();
    assert_eq!(named, "files/engines/example/proof/knob-check.json");
    let m: serde_json::Value = serde_json::from_slice(&read(&c.manifest_path)).unwrap();
    assert!(
        m["files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["path"] == named),
        "the manifest does not list `{named}`, so Fire would not find the knob's check"
    );
    assert_eq!(unpacked[named], body);
}

/// A shallow clone has no trustworthy commit count: compile refuses it unless --release is given.
#[test]
fn shallow_clone_needs_an_explicit_release() {
    let tmp = temp_dir("shallow");
    let src = tmp.join("src");
    copy_dir(&fixtures().join("valid").join("base"), &src);
    let hooks = tmp.join("no-hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hooks_cfg = format!("core.hooksPath={}", hooks.display());
    let git = |dir: &Path, args: &[&str]| {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=kb-test",
                "-c",
                "user.email=kb-test@example.org",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(["-c", &hooks_cfg])
            .args(args)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        assert!(ok, "git {args:?} failed");
    };
    git(&src, &["init", "-q"]);
    git(&src, &["add", "-A"]);
    git(&src, &["commit", "-q", "-m", "one"]);
    git(&src, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let url = format!("file://{}", src.display().to_string().replace('\\', "/"));
    let clone = tmp.join("clone");
    let ok = Command::new("git")
        .args(["clone", "-q", "--depth", "1", &url])
        .arg(&clone)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    assert!(ok, "shallow clone failed");
    let mut opts = kb::compile::Options {
        root: clone.clone(),
        channel: "edge".into(),
        out: tmp.join("out"),
        validate: kb::checks::Options {
            today: Some(today()),
            ..Default::default()
        },
        ..Default::default()
    };
    match kb::compile::compile(&opts) {
        Err(kb::compile::Error::Other(e)) => assert!(e.contains("shallow"), "{e}"),
        other => panic!(
            "expected a shallow-clone refusal, got {:?}",
            other.map(|c| c.release)
        ),
    }
    opts.release = Some(2);
    let c = kb::compile::compile(&opts)
        .map_err(|e| format!("{e:?}"))
        .unwrap();
    assert_eq!(c.release, 2);
    // The full clone counts its commits.
    let mut full = opts;
    full.root = src;
    full.release = None;
    full.out = tmp.join("out-full");
    let c = kb::compile::compile(&full)
        .map_err(|e| format!("{e:?}"))
        .unwrap();
    assert_eq!(c.release, 2);
    // A replacement history has a nonzero base. Dirty edits cannot affect a rebuild.
    let folder = full.root.join(".github");
    std::fs::create_dir_all(&folder).unwrap();
    let base = folder.join("release-base");
    std::fs::write(&base, "1100\n").unwrap();
    git(&full.root, &["add", ".github/release-base"]);
    git(&full.root, &["commit", "-q", "-m", "release base"]);
    std::fs::write(&base, "-1\n").unwrap();
    full.out = tmp.join("out-offset");
    let c = kb::compile::compile(&full)
        .map_err(|e| format!("{e:?}"))
        .unwrap();
    assert_eq!(c.release, 1103);
    git(&full.root, &["commit", "-qam", "invalid base"]);
    match kb::compile::compile(&full) {
        Err(kb::compile::Error::Other(e)) => assert!(e.contains("invalid release base"), "{e}"),
        _ => panic!("expected an invalid release base refusal"),
    }
    for value in [" 1100\n", "1100 \n", "1100\r\n", "01\n"] {
        // Use the committed bytes even on systems that normally convert line endings.
        std::fs::write(&base, value).unwrap();
        git(
            &full.root,
            &["-c", "core.autocrlf=false", "commit", "-qam", "bad spacing"],
        );
        match kb::compile::compile(&full) {
            Err(kb::compile::Error::Other(e)) => assert!(e.contains("invalid release base"), "{e}"),
            _ => panic!("expected an invalid release base refusal for {value:?}"),
        }
    }
}

/// The CLI round trip a maintainer runs locally.
#[test]
fn cli_sign_verify_tamper() {
    let tmp = temp_dir("cli");
    let out = tmp.join("out");
    let src = base_copy("cli-src");
    let run = |args: &[&str]| {
        Command::new(kb_bin())
            .args(args)
            .env_remove("FIRE_KB_DENYLIST")
            .env_remove("FIRE_KB_SIGNING_KEY")
            .output()
            .unwrap()
    };
    let o = run(&[
        "compile",
        "--root",
        src.to_str().unwrap(),
        "--channel",
        "edge",
        "--out",
        out.to_str().unwrap(),
        "--release",
        "4",
        "--commit",
        COMMIT,
        "--source-date-epoch",
        &CREATED.to_string(),
    ]);
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let keys = tmp.join("keys");
    let o = run(&[
        "keygen",
        "--out-dir",
        keys.to_str().unwrap(),
        "--name",
        "dev-cli",
    ]);
    assert!(o.status.success());
    let manifest = out.join("manifest.json");
    let key_text = std::fs::read_to_string(keys.join("dev-cli.key")).unwrap();
    let o = Command::new(kb_bin())
        .args([
            "sign",
            "--manifest",
            manifest.to_str().unwrap(),
            "--role",
            "dev",
        ])
        .env("FIRE_KB_SIGNING_KEY", key_text)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let pubkey = format!("dev={}", keys.join("dev-cli.pub").display());
    let now = "2026-11-13T00:00:00Z";
    let o = run(&[
        "verify",
        "--manifest",
        manifest.to_str().unwrap(),
        "--key",
        &pubkey,
        "--channel",
        "edge",
        "--now",
        now,
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let bundle = out.join("kb-1-edge-4.tar.zst");
    let mut bytes = read(&bundle);
    bytes[100] ^= 0x01;
    std::fs::write(&bundle, bytes).unwrap();
    let o = run(&[
        "verify",
        "--manifest",
        manifest.to_str().unwrap(),
        "--key",
        &pubkey,
        "--now",
        now,
        "--format",
        "json",
    ]);
    assert_eq!(o.status.code(), Some(1));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["reason"], "BUNDLE_HASH_MISMATCH");
    // Without a key the signer says what is missing.
    let o = run(&[
        "sign",
        "--manifest",
        manifest.to_str().unwrap(),
        "--role",
        "dev",
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("FIRE_KB_SIGNING_KEY"));
}

/// The two signatures of a `beta` or `stable` release, made as the publish job makes them: one
/// `kb sign` per key, each key alone in the environment, then `kb verify` with the channel's
/// folder of public keys. Either signature without the other is refused.
#[test]
fn cli_signs_beta_and_stable_with_the_ci_and_the_maintainer_key() {
    for channel in ["beta", "stable"] {
        let tmp = temp_dir(&format!("cli-two-keys-{channel}"));
        let release = compile(
            &base_copy(&format!("cli-two-keys-{channel}-src")),
            channel,
            &tmp.join("out"),
            5,
        );
        let manifest = release.manifest_path.to_str().unwrap();
        // The secret halves are kept apart from the folder the verifier reads.
        let secrets = tmp.join("secrets");
        let keys_dir = tmp.join("keys");
        std::fs::create_dir_all(&keys_dir).unwrap();
        for name in ["ci-a", "maintainer-a"] {
            throwaway_key(&secrets, name);
            let public = format!("{name}.pub");
            std::fs::copy(secrets.join(&public), keys_dir.join(&public)).unwrap();
        }
        let sign = |role: &str| {
            let key = std::fs::read_to_string(secrets.join(format!("{role}-a.key"))).unwrap();
            let o = Command::new(kb_bin())
                .args(["sign", "--manifest", manifest, "--role", role])
                .env("FIRE_KB_SIGNING_KEY", key)
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        };
        let verify = || {
            let o = Command::new(kb_bin())
                .args(["verify", "--manifest", manifest, "--channel", channel])
                .args(["--keys-dir", keys_dir.to_str().unwrap()])
                .args(["--now", "2026-11-13T00:00:00Z", "--format", "json"])
                .output()
                .unwrap();
            let answer: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
            (o.status.code(), answer)
        };
        let signature = verify::sig_path(&release.manifest_path);

        for alone in ["ci", "maintainer"] {
            let _ = std::fs::remove_file(&signature);
            sign(alone);
            let (code, answer) = verify();
            assert_eq!(code, Some(1), "{channel}, {alone} alone");
            assert_eq!(answer["reason"], "SIGNATURE_POLICY_NOT_MET", "{answer}");
        }
        // The maintainer's signature stands; the CI's joins it.
        sign("ci");
        let (code, answer) = verify();
        assert_eq!(code, Some(0), "{channel}: {answer}");
        assert_eq!(answer["roles"], serde_json::json!(["maintainer", "ci"]));
    }
}

/// The public keys the repository holds satisfy each channel's policy, and none is trusted where
/// the policy has no place for it: the publish job verifies every release with these folders, and
/// a development key counts on `edge` alone.
#[test]
fn the_key_folders_hold_the_roles_their_channel_needs() {
    for channel in ["edge", "beta", "stable"] {
        let keys = Keys::from_dir(&repo_root().join("keys").join(channel)).unwrap();
        let roles: Vec<Role> = keys.keys.iter().map(|(role, _)| *role).collect();
        for role in &roles {
            assert!(
                verify::role_allowed(channel, *role),
                "keys/{channel} trusts a `{}` key",
                role.as_str()
            );
        }
        let satisfied = verify::accepted_role_sets(channel)
            .iter()
            .any(|set| set.iter().all(|role| roles.contains(role)));
        assert!(satisfied, "keys/{channel} cannot satisfy its own policy");
        let ids: std::collections::BTreeSet<_> =
            keys.keys.iter().map(|(_, key)| key.key_id).collect();
        assert_eq!(
            ids.len(),
            keys.keys.len(),
            "keys/{channel} trusts one key in two roles"
        );
    }
}

/// What a row may now say about its load, its token counts, the estimate that stood and its
/// coefficients (K09, D-K09-1) changes nothing a release ships: `index/results.json` is byte for
/// byte what it is without them, and the time box of a tuning is where a reader looks for it,
/// with what it rests on.
#[test]
fn new_row_fields_leave_the_results_index_as_it_was_and_the_time_box_is_in_the_policy_index() {
    let read_index = |tree: &std::path::Path, name: &str, out: &str| -> Vec<u8> {
        let tmp = temp_dir(out);
        let c = compile(tree, "edge", &tmp.join("out"), 7);
        let unpacked =
            kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
        unpacked[name].clone()
    };
    let with = base_copy("row-with-new-fields");
    let results_with = read_index(&with, "index/results.json", "with-out");

    let without = base_copy("row-without-new-fields");
    let rows = without.join("results/rows/example/2026-11.jsonl");
    let mut text = std::fs::read_to_string(&rows).unwrap();
    for added in [
        r#","engine_prompt_tokens":498,"prompt_sizing":"estimate","in_flight":0,"queued_ms":0.4"#,
        r#","engine_completion_tokens":128"#,
        r#""load_ms":5000,"#,
        r#","cpu_busy_percent":81.0,"logical_processors":8,"load_window_ms":4200,"require_held":true"#,
        r#","coefficients":{"estimator_version":1,"pool":"ram","achieved_gbps":22.9,"bandwidth_fraction":0.382,"priors":{"bandwidth_fraction":"prior.example-ram.fraction"}}"#,
    ] {
        assert_eq!(text.matches(added).count(), 1, "{added}");
        text = text.replace(added, "");
    }
    std::fs::write(&rows, text).unwrap();
    let results_without = read_index(&without, "index/results.json", "without-out");
    assert_eq!(results_with, results_without);

    let policy: serde_json::Value =
        serde_json::from_slice(&read_index(&with, "index/policy.json", "policy-out")).unwrap();
    let tuning = &policy["thresholds"]["tuning"];
    assert_eq!(tuning["budget_seconds"], 300);
    assert_eq!(tuning["basis"], "proposal");
    assert!(tuning["note"].as_str().is_some_and(|note| !note.is_empty()));
}

/// A row read at another project's page is counted and enters no median: the index has no member
/// for its address, so the figure would travel without its source (K19, D-K19-3).
#[test]
fn a_public_row_enters_no_median() {
    let tree = base_copy("public-row");
    let rows = tree.join("results/rows/example/2026-11.jsonl");
    let text = std::fs::read_to_string(&rows).unwrap();
    let ours = r#""source":"ours","source_url":null"#;
    assert_eq!(text.matches(ours).count(), 1);
    let public = r#""source":"public","source_url":"https://example.org/table""#;
    std::fs::write(&rows, text.replace(ours, public)).unwrap();
    let c = compile(&tree, "edge", &temp_dir("public-row-out").join("out"), 7);
    let unpacked =
        kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    assert_eq!(results["rows_total"], 1);
    assert_eq!(results["exact"], serde_json::json!([]));
}

/// A machine that cannot tell whether it is on mains power, or whether it is throttled, can still
/// state a row: the condition is `null`, the row is valid and counted, and no median rests on it.
/// Not known is not "no". Each condition alone, and both at once (K08, D-K08-2; Fire's `KR-84`).
#[test]
fn a_row_with_a_condition_not_known_is_kept_and_enters_no_median() {
    let results_of = |name: &str, unknown: &[&str]| -> serde_json::Value {
        let tree = base_copy(name);
        let rows = tree.join("results/rows/example/2026-11.jsonl");
        let mut text = std::fs::read_to_string(&rows).unwrap();
        for known in unknown {
            assert_eq!(text.matches(known).count(), 1, "{known}");
            let (field, _) = known.split_once(':').unwrap();
            text = text.replace(known, &format!("{field}:null"));
        }
        std::fs::write(&rows, text).unwrap();
        // `compile` validates first, and panics on a row the schema refuses.
        let tmp = temp_dir(&format!("{name}-out"));
        let c = compile(&tree, "edge", &tmp.join("out"), 7);
        let unpacked =
            kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap()
    };
    let (on_ac, throttle) = (r#""on_ac":true"#, r#""thermal_throttle":false"#);

    // Both known: the row is counted and a median rests on it.
    let known = results_of("row-conditions-known", &[]);
    assert_eq!(known["rows_total"], 1);
    assert_ne!(known["exact"].as_array().unwrap().len(), 0, "{known}");

    for (name, unknown) in [
        ("row-on-ac-not-known", &[on_ac][..]),
        ("row-condition-not-known", &[throttle][..]),
        ("row-conditions-not-known", &[on_ac, throttle][..]),
    ] {
        let results = results_of(name, unknown);
        assert_eq!(results["rows_total"], 1, "{name}");
        assert_eq!(results["exact"].as_array().unwrap().len(), 0, "{name}");
    }
}
