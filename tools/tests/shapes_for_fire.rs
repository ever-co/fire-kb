//! The shapes Fire asked the schema to state (Fire's spec F01 §7.2, `KR-FREQ-1` … `KR-FREQ-14`; the
//! requests K11 and K12 made of Fire): each validates where it is written as meant, and each of
//! the validator's own rules about one is refused with its code.
//!
//! No fixture file states any of them: every test writes its members into a copy of the valid
//! base, so the base stays what every other test expects.

mod common;

use std::path::Path;

use common::*;
use kb::findings::Severity;

const INSTALL: &str = "engines/example/recipes/install.yaml";
const SERVE: &str = "engines/example/recipes/serve.yaml";
const SERVICE: &str = "engines/example/service.yaml";
const ENGINE: &str = "engines/example/article.md";
const MODEL: &str = "models/example-family/example-model-1b.md";
const RUNTIME: &str = "runtimes/example-runtime/article.md";
const PINS: &str = "artifacts/example.yaml";

/// Replaces `from`, which stands exactly once in `file`, with `to`.
fn swap(tree: &Path, file: &str, from: &str, to: &str) {
    let path = tree.join(file);
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(text.matches(from).count(), 1, "{file}: `{from}`");
    std::fs::write(&path, text.replace(from, to)).unwrap();
}

fn append(tree: &Path, file: &str, more: &str) {
    let path = tree.join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}{more}")).unwrap();
}

/// The codes of every finding that is not a notice, sorted.
fn codes(tree: &Path) -> Vec<String> {
    let report = kb::checks::validate(tree, &options(None, None)).unwrap();
    let mut codes: Vec<String> = report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .map(|f| format!("{} {}", f.code, f.file))
        .collect();
    codes.sort();
    codes.dedup();
    codes
}

fn has(tree: &Path, code: &str, file: &str) -> bool {
    codes(tree).contains(&format!("{code} {file}"))
}

const MEDIA: &str = "engines/media/adapter.yaml";
const RESULT: &str = "result: /media/v1/jobs/{id}/output";
const NAMED: &str = "result: /media/v1/jobs/{id}/{result}\n    result_at: data.outputs[0].name";
const QUERY: &str = "result: /media/v1/output\n    result_at: data.outputs[0].name\n    status_id_at: data.id\n    result_param: filename";

#[test]
fn cancellation_is_an_optional_condition_independent_of_the_cancel_request() {
    let cancel = "cancel: /media/v1/jobs/{id}/cancel";
    let tree = base_copy("job-cancellation");
    swap(
        &tree,
        MEDIA,
        cancel,
        "cancelled_when: { path: 'data.states[0]', eq: cancelled }",
    );
    assert_eq!(codes(&tree), Vec::<String>::new());
    for (n, condition) in [
        "{ path: 'data[].state', eq: cancelled }",
        "{ path: status }",
        "{ path: status, eq: [cancelled] }",
        "{ path: status, eq: true, extra: true }",
    ]
    .into_iter()
    .enumerate()
    {
        let bad = base_copy(&format!("job-bad-cancellation-{n}"));
        swap(&bad, MEDIA, cancel, &format!("cancelled_when: {condition}"));
        assert!(has(&bad, "C01_DATA_SCHEMA", MEDIA), "{condition}");
    }
}

#[test]
fn result_parameter_requires_one_filename_and_the_status_identity() {
    let tree = base_copy("job-parameter");
    swap(&tree, MEDIA, RESULT, QUERY);
    assert_eq!(codes(&tree), Vec::<String>::new());
    for (n, (from, to)) in [
        ("    status_id_at: data.id\n", ""),
        ("    result_at: data.outputs[0].name\n", ""),
        ("result: /media/v1/output", "result: /media/v1/{result}"),
        (
            "status: /media/v1/jobs/{id}",
            "status: /media/v1/jobs/current",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let bad = base_copy(&format!("job-param-pair-{n}"));
        swap(&bad, MEDIA, RESULT, QUERY);
        swap(&bad, MEDIA, from, to);
        assert!(has(&bad, "C05_ADAPTER_JOBS", MEDIA), "{from}");
    }
}

#[test]
fn result_parameter_and_status_path_have_bounded_grammars() {
    for (n, (from, to)) in [
        ("filename", "x&other"),
        ("filename", "name=value"),
        ("filename", "1file"),
        (
            "filename",
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklm",
        ),
        ("status_id_at: data.id", "status_id_at: data[].id"),
        ("/media/v1/output", "/media/v1/output?file={result}"),
    ]
    .into_iter()
    .enumerate()
    {
        let tree = base_copy(&format!("job-param-key-{n}"));
        swap(&tree, MEDIA, RESULT, QUERY);
        swap(&tree, MEDIA, from, to);
        assert!(has(&tree, "C01_DATA_SCHEMA", MEDIA), "{to}");
    }
}

#[test]
fn a_job_can_fetch_a_result_named_in_its_status() {
    let tree = base_copy("job-named-output");
    swap(&tree, MEDIA, RESULT, NAMED);
    assert_eq!(codes(&tree), Vec::<String>::new());
    let built = compile(&tree, "edge", &temp_dir("job-named-index"), 7);
    let archive = std::fs::read(built.bundle_path).unwrap();
    let files = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let index: serde_json::Value = serde_json::from_slice(&files["index/adapters.json"]).unwrap();
    let media = index["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["engine"] == "engine.media")
        .unwrap();
    let jobs = &media["adapter"]["jobs"];
    assert_eq!(jobs["result"], "/media/v1/jobs/{id}/{result}");
    assert_eq!(jobs["result_at"], "data.outputs[0].name");
}

#[test]
fn a_job_must_pair_a_name_with_one_result_segment_and_poll_by_id() {
    for (n, (from, to)) in [
        ("{id}/{result}", "{id}/output"),
        ("{id}/{result}", "{id}/{result}/{result}"),
        ("{id}/{result}", "{id}/{result}.mp4"),
        ("{id}/{result}", "{id}/{id}/{result}"),
        ("{id}/{result}", "{id}/{result}}"),
        ("submit: /media/v1/video", "submit: /media/v1/{id}"),
        ("    result_at: data.outputs[0].name\n", ""),
        ("status: /media/v1/jobs/{id}", "status: /media/v1/jobs"),
        ("submit: /media/v1/video", "submit: /media/v1/{result}"),
        (
            "cancel: /media/v1/jobs/{id}/cancel",
            "cancel: /media/v1/jobs/{result}/cancel",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let tree = base_copy(&format!("job-bad-output-{n}"));
        swap(&tree, MEDIA, RESULT, NAMED);
        swap(&tree, MEDIA, from, to);
        assert!(has(&tree, "C05_ADAPTER_JOBS", MEDIA), "{to}");
    }
}

/// A model-file pin for one more file of a folder.
fn file_pin(id: &str, digit: char) -> String {
    format!(
        "\n- id: {id}\n  kind: model-file\n  urls: [\"https://example.org/models/example-model-1b/resolve/0123456789abcdef0123456789abcdef01234567/{id}\"]\n  bytes: 4096\n  sha256: \"{}\"\n  licence: Apache-2.0\n  restricted: none\n  requires_acceptance: false\n  supply_chain: hashed-archive\n  gated: false\n  format: json\n",
        digit.to_string().repeat(64)
    )
}

/// Every member of the batch, written as meant, into the valid base.
fn with_every_shape(name: &str) -> std::path::PathBuf {
    let tree = base_copy(name);

    // KR-FREQ-1, 2 and 12: an archive laid over the main one, the main one's top folder dropped,
    // and the known-bad combination the variant guards against.
    swap(
        &tree,
        INSTALL,
        "    priority: 50\n    provenance:\n      status: verified",
        "    priority: 50\n    guards: [fix.example-problem]\n    provenance:\n      status: verified",
    );
    swap(
        &tree,
        INSTALL,
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }",
        "      - { id: get-over, kind: fetch, artifact: example.engine.linux-arm64 }\n      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, over: [example.engine.linux-arm64], drop_top_folder: true, dest: \"{engine_dir}\" }",
    );

    // KR-FREQ-3 and 9: the address as one prefixed value, and the instance's own folder.
    swap(
        &tree,
        SERVICE,
        "\"--host\", \"127.0.0.1\", \"--port\", \"{port}\",",
        "{ prefix: \"--listen=127.0.0.1:\", ref: \"{port}\" }, \"--model-dir\", \"{model_dir}\", { prefix: \"--kept=\", ref: \"{kept_dir}\" },",
    );
    swap(
        &tree,
        SERVICE,
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\" }",
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\", EXAMPLE_HOME: \"{state_dir}\", EXAMPLE_ADDRESS: { prefix: \"127.0.0.1:\", ref: \"{port}\" } }",
    );

    // KR-FREQ-4 and 7: the model's folder as a parameter, and a folder a step keeps.
    swap(
        &tree,
        SERVE,
        "  model_name: { type: ref, ref: model_id, from: plan }",
        "  model_name: { type: ref, ref: model_id, from: plan }\n  model_dir: { type: ref, ref: model_folder, from: plan }\n  kept_dir: { type: ref, ref: fire_path, default: \"models/derived/example\", from: plan }",
    );
    swap(
        &tree,
        SERVE,
        "      - { id: register, kind: service, op: register, service: example-server }",
        "      - { id: import, kind: run, bin: \"{engine_dir}/example-server\", args: [\"--import\", \"{model_path}\", { prefix: \"--threads=\", ref: \"{threads}\" }], env: { EXAMPLE_MODE: { prefix: \"ctx:\", ref: \"{context}\" } }, expect: { exit: 0 }, keep_as: \"{kept_dir}\" }\n      - { id: register, kind: service, op: register, service: example-server }",
    );

    // KR-FREQ-8 and 14: the build as a folder of two files, and its issue with one engine.
    append(&tree, PINS, &file_pin("example-model-1b.config", '7'));
    swap(
        &tree,
        MODEL,
        "trust: vendor, engines: [engine.example] }",
        "trust: vendor, engines: [engine.example], folder: [{ path: config.json, artifact: example-model-1b.config }, { path: weights/model.gguf, artifact: example-model-1b.gguf.q4-k-m }], issues: [{ engine: engine.example, fix: fix.example-problem }] }",
    );

    // KR-FREQ-13: the engine's switches that stay off.
    swap(
        &tree,
        ENGINE,
        "known_bad: [fix.example-problem]",
        "known_bad: [fix.example-problem]\npinned_off:\n  - { arg: \"--experimental\", why: \"It changes what the model answers.\" }\n  - { env: EXAMPLE_FAST, value: \"0\", why: \"It skips work the answer depends on.\" }",
    );

    // KR-FREQ-6: the tool's program by name, and the interpreter's placeholder.
    swap(
        &tree,
        RUNTIME,
        "pin: { build: r7, pinned: 2026-11-01 }",
        "pin: { build: r7, pinned: 2026-11-01 }\npy_env:\n  program: bin/tool\n  args: [build, \"--interpreter\", \"{interpreter}\", \"--into\", \"{dest}\", \"--lock\", \"{lock}\"]",
    );
    tree
}

#[test]
fn every_shape_written_as_meant_validates() {
    let tree = with_every_shape("shapes-valid");
    assert!(codes(&tree).is_empty(), "{:?}", codes(&tree));
}

#[test]
fn seven_zip_survives_validation_and_compilation_for_both_unpack_pins() {
    let tree = with_every_shape("shapes-seven-zip");
    let pins = tree.join(PINS);
    let original = std::fs::read_to_string(&pins).unwrap();
    assert_eq!(original.matches("format: tar.gz").count(), 2);
    std::fs::write(&pins, original.replace("tar.gz", "7z")).unwrap();
    assert!(codes(&tree).is_empty(), "{:?}", codes(&tree));
    let compiled = compile(&tree, "edge", &temp_dir("shapes-seven-zip-out"), 7);
    let archive = std::fs::read(compiled.bundle_path).unwrap();
    let files = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let data: serde_json::Value = serde_json::from_slice(&files["index/artifacts.json"]).unwrap();
    for id in ["example.engine.linux-x64", "example.engine.linux-arm64"] {
        let item = data["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["pin"]["id"] == id)
            .unwrap();
        assert_eq!(item["pin"]["format"], "7z");
    }
}

#[test]
fn the_same_tree_compiles_and_carries_each_member_into_its_index() {
    // What Fire reads is the compiled index, not the files: a member the compiler dropped would
    // validate here and never arrive.
    let tree = with_every_shape("shapes-compiled");
    let out = temp_dir("shapes-compiled-out");
    let compiled = compile(&tree, "edge", &out, 7);
    let archive = std::fs::read(&compiled.bundle_path).unwrap();
    let unpacked = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let index = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&unpacked[&format!("index/{name}.json")]).unwrap()
    };
    let found = |items: &serde_json::Value, at: &str, id: &str| -> serde_json::Value {
        items
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item.pointer(at).and_then(serde_json::Value::as_str) == Some(id))
            .unwrap_or_else(|| panic!("{id} is not in the index"))
            .clone()
    };

    let recipes = index("recipes");
    let install = found(&recipes["items"], "/recipe/id", "engine.example/install");
    let variant = &install["recipe"]["variants"][0];
    assert_eq!(
        variant["guards"],
        serde_json::json!(["fix.example-problem"])
    );
    let unpack = &variant["steps"][2];
    assert_eq!(
        unpack["over"],
        serde_json::json!(["example.engine.linux-arm64"])
    );
    assert_eq!(unpack["drop_top_folder"], true);
    // The archive laid over is a download of the variant, counted once.
    let downloads: Vec<&str> = install["variants"][0]["downloads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["artifact"].as_str().unwrap())
        .collect();
    assert_eq!(
        downloads,
        ["example.engine.linux-arm64", "example.engine.linux-x64"]
    );

    let serve = found(&recipes["items"], "/recipe/id", "engine.example/serve");
    assert_eq!(
        serve["recipe"]["params"]["model_dir"]["ref"],
        "model_folder"
    );
    let import = &serve["recipe"]["variants"][0]["steps"][1];
    assert_eq!(import["keep_as"], "{kept_dir}");
    assert_eq!(
        import["args"][2],
        serde_json::json!({ "prefix": "--threads=", "ref": "{threads}" })
    );
    assert_eq!(
        import["env"]["EXAMPLE_MODE"],
        serde_json::json!({ "prefix": "ctx:", "ref": "{context}" })
    );

    let services = index("services");
    let service = found(&services["items"], "/service/id", "example-server");
    assert_eq!(
        service["service"]["exec"]["args"][0],
        serde_json::json!({ "prefix": "--listen=127.0.0.1:", "ref": "{port}" })
    );
    assert_eq!(
        service["service"]["exec"]["env"]["EXAMPLE_HOME"],
        "{state_dir}"
    );

    let models = index("models");
    let model = found(&models["models"], "/id", "model.example-model-1b");
    assert_eq!(
        model["artifacts"][0]["folder"],
        serde_json::json!([
            { "path": "config.json", "artifact": "example-model-1b.config" },
            { "path": "weights/model.gguf", "artifact": "example-model-1b.gguf.q4-k-m" }
        ])
    );
    assert_eq!(
        model["artifacts"][0]["issues"],
        serde_json::json!([{ "engine": "engine.example", "fix": "fix.example-problem" }])
    );

    let articles = index("articles");
    let engine = found(&articles["items"], "/id", "engine.example");
    assert_eq!(engine["meta"]["pinned_off"][0]["arg"], "--experimental");
    assert_eq!(engine["meta"]["pinned_off"][1]["env"], "EXAMPLE_FAST");
    assert_eq!(engine["meta"]["pinned_off"][1]["value"], "0");
    let runtime = found(&articles["items"], "/id", "runtime.example-runtime");
    assert_eq!(runtime["meta"]["py_env"]["program"], "bin/tool");
    assert_eq!(runtime["meta"]["py_env"]["args"][2], "{interpreter}");
}

#[test]
fn an_archive_laid_over_another_is_neither_the_first_nor_one_beside_it() {
    let tree = with_every_shape("shapes-over-itself");
    swap(
        &tree,
        INSTALL,
        "over: [example.engine.linux-arm64]",
        "over: [example.engine.linux-x64]",
    );
    assert!(has(&tree, "C02_UNPACK_OVER", INSTALL), "{:?}", codes(&tree));

    let tree = with_every_shape("shapes-over-also");
    swap(
        &tree,
        INSTALL,
        "over: [example.engine.linux-arm64]",
        "also: [example.engine.linux-arm64], over: [example.engine.linux-arm64]",
    );
    assert!(has(&tree, "C02_UNPACK_OVER", INSTALL), "{:?}", codes(&tree));
}

#[test]
fn an_unpack_drops_its_top_folder_or_says_nothing() {
    let tree = with_every_shape("shapes-drop-false");
    swap(
        &tree,
        INSTALL,
        "drop_top_folder: true",
        "drop_top_folder: false",
    );
    assert!(
        has(&tree, "C02_RECIPE_SCHEMA", INSTALL),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn a_prefix_is_followed_by_a_value_and_never_by_the_secret() {
    // The secret after a prefix, in the environment.
    let tree = with_every_shape("shapes-prefixed-secret");
    swap(
        &tree,
        SERVICE,
        "EXAMPLE_ADDRESS: { prefix: \"127.0.0.1:\", ref: \"{port}\" }",
        "EXAMPLE_ADDRESS: { prefix: \"key=\", ref: \"{upstream_key}\" }",
    );
    assert!(has(&tree, "C02_PREFIXED", SERVICE), "{:?}", codes(&tree));

    // A `bool` after a prefix, in a step's arguments.
    let tree = with_every_shape("shapes-prefixed-bool");
    swap(
        &tree,
        SERVE,
        "  model_dir: { type: ref, ref: model_folder, from: plan }",
        "  model_dir: { type: ref, ref: model_folder, from: plan }\n  loud: { type: bool, default: false, from: user }",
    );
    swap(
        &tree,
        SERVE,
        "{ prefix: \"--threads=\", ref: \"{threads}\" }",
        "{ prefix: \"--loud=\", ref: \"{loud}\" }",
    );
    assert!(has(&tree, "C02_PREFIXED", SERVE), "{:?}", codes(&tree));

    // A prefix that holds a space, a brace or nothing is not the schema's.
    for (case, prefix) in [("space", "--name "), ("brace", "--a={b}"), ("empty", "")] {
        let tree = with_every_shape(&format!("shapes-prefix-{case}"));
        swap(
            &tree,
            SERVE,
            "{ prefix: \"--threads=\", ref: \"{threads}\" }",
            &format!("{{ prefix: \"{prefix}\", ref: \"{{threads}}\" }}"),
        );
        assert!(
            has(&tree, "C02_RECIPE_SCHEMA", SERVE),
            "{case}: {:?}",
            codes(&tree)
        );
    }

    // The reference of a prefixed value is a declared parameter, like any other.
    let tree = with_every_shape("shapes-prefixed-undeclared");
    swap(
        &tree,
        SERVE,
        "{ prefix: \"--threads=\", ref: \"{threads}\" }",
        "{ prefix: \"--threads=\", ref: \"{nothing}\" }",
    );
    assert!(has(&tree, "C02_UNTYPED_PARAM", SERVE), "{:?}", codes(&tree));
}

#[test]
fn a_port_told_only_after_a_prefix_is_a_port_told() {
    // The definition of `with_every_shape` names `{port}` only inside prefixed values, and a
    // managed service that never passes its port cannot be started.
    let tree = with_every_shape("shapes-port-prefixed");
    let text = std::fs::read_to_string(tree.join(SERVICE)).unwrap();
    assert!(!text.contains("\"{port}\","), "{text}");
    assert!(
        !has(&tree, "C02_SERVICE_REF", SERVICE),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn the_instances_own_folder_is_no_recipe_parameter() {
    let tree = with_every_shape("shapes-state-dir-param");
    swap(
        &tree,
        SERVE,
        "  model_dir: { type: ref, ref: model_folder, from: plan }",
        "  model_dir: { type: ref, ref: model_folder, from: plan }\n  state_dir: { type: ref, ref: fire_path, default: \"models/x\", from: plan }",
    );
    assert!(has(&tree, "C02_RESERVED_NAME", SERVE), "{:?}", codes(&tree));
}

#[test]
fn a_kept_folder_is_a_models_folder() {
    let tree = with_every_shape("shapes-keep-as");
    swap(
        &tree,
        SERVE,
        "default: \"models/derived/example\"",
        "default: \"engines/example/derived\"",
    );
    assert!(has(&tree, "C02_KEEP_AS", SERVE), "{:?}", codes(&tree));

    let tree = with_every_shape("shapes-keep-as-outside");
    swap(
        &tree,
        SERVE,
        "keep_as: \"{kept_dir}\"",
        "keep_as: \"/tmp/kept\"",
    );
    assert!(
        has(&tree, "C02_PATH_OUTSIDE_ROOTS", SERVE),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn a_models_folder_holds_its_build_once_and_files_that_can_lie_together() {
    // The build's own artifact is not one of the folder's files.
    let tree = with_every_shape("shapes-folder-without-own");
    swap(
        &tree,
        MODEL,
        "{ path: weights/model.gguf, artifact: example-model-1b.gguf.q4-k-m }",
        "{ path: weights/model.gguf, artifact: example-model-1b.config }",
    );
    assert!(has(&tree, "C05_MODEL_FOLDER", MODEL), "{:?}", codes(&tree));

    // Two paths that are one but for letter case.
    let tree = with_every_shape("shapes-folder-case");
    swap(
        &tree,
        MODEL,
        "path: weights/model.gguf",
        "path: CONFIG.json",
    );
    assert!(has(&tree, "C05_MODEL_FOLDER", MODEL), "{:?}", codes(&tree));

    // A file that is no model file.
    let tree = with_every_shape("shapes-folder-kind");
    swap(
        &tree,
        MODEL,
        "{ path: config.json, artifact: example-model-1b.config }",
        "{ path: config.json, artifact: example.engine.linux-x64 }",
    );
    assert!(has(&tree, "C05_MODEL_FOLDER", MODEL), "{:?}", codes(&tree));

    // A file that is no pin at all.
    let tree = with_every_shape("shapes-folder-unresolved");
    swap(
        &tree,
        MODEL,
        "{ path: config.json, artifact: example-model-1b.config }",
        "{ path: config.json, artifact: example-model-1b.absent }",
    );
    assert!(
        has(&tree, "C05_UNRESOLVED_REF", MODEL),
        "{:?}",
        codes(&tree)
    );

    // A path that leaves the folder, or is absolute, is not the schema's.
    for (case, path) in [
        ("parent", "../config.json"),
        ("absolute", "/config.json"),
        ("hidden", ".config"),
    ] {
        let tree = with_every_shape(&format!("shapes-folder-{case}"));
        swap(
            &tree,
            MODEL,
            "path: config.json",
            &format!("path: \"{path}\""),
        );
        assert!(
            has(&tree, "C01_FRONTMATTER_SCHEMA", MODEL),
            "{case}: {:?}",
            codes(&tree)
        );
    }

    // A folder and parts are two ways to hand files over, and a build states one.
    let tree = with_every_shape("shapes-folder-and-parts");
    swap(
        &tree,
        MODEL,
        "issues: [{ engine: engine.example, fix: fix.example-problem }] }",
        "parts: [{ role: codec, artifact: example-model-1b.config }] }",
    );
    assert!(
        has(&tree, "C01_FRONTMATTER_SCHEMA", MODEL),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn an_issue_is_about_an_engine_that_loads_the_build_and_a_fix_that_exists() {
    let tree = with_every_shape("shapes-issue-engine");
    swap(
        &tree,
        MODEL,
        "issues: [{ engine: engine.example, fix: fix.example-problem }]",
        "issues: [{ engine: engine.media, fix: fix.example-problem }]",
    );
    assert!(has(&tree, "C05_MODEL_ISSUE", MODEL), "{:?}", codes(&tree));

    let tree = with_every_shape("shapes-issue-fix");
    swap(
        &tree,
        MODEL,
        "issues: [{ engine: engine.example, fix: fix.example-problem }]",
        "issues: [{ engine: engine.example, fix: fix.no-such-fix }]",
    );
    assert!(
        has(&tree, "C05_UNRESOLVED_REF", MODEL),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn a_guard_is_a_fix_article() {
    let tree = with_every_shape("shapes-guards");
    swap(
        &tree,
        INSTALL,
        "guards: [fix.example-problem]",
        "guards: [fix.no-such-fix]",
    );
    assert!(
        has(&tree, "C05_UNRESOLVED_REF", INSTALL),
        "{:?}",
        codes(&tree)
    );

    let tree = with_every_shape("shapes-guards-not-a-fix");
    swap(
        &tree,
        INSTALL,
        "guards: [fix.example-problem]",
        "guards: [engine.example]",
    );
    assert!(
        has(&tree, "C02_RECIPE_SCHEMA", INSTALL),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn a_pinned_switch_is_an_argument_or_an_environment_name_with_its_reason() {
    for (case, entry) in [
        (
            "both",
            "{ arg: \"--experimental\", env: EXAMPLE_X, why: \"Both.\" }",
        ),
        ("neither", "{ value: \"0\", why: \"Neither.\" }"),
        ("no-reason", "{ arg: \"--experimental\" }"),
    ] {
        let tree = with_every_shape(&format!("shapes-pinned-{case}"));
        swap(
            &tree,
            ENGINE,
            "  - { arg: \"--experimental\", why: \"It changes what the model answers.\" }",
            &format!("  - {entry}"),
        );
        assert!(
            has(&tree, "C01_FRONTMATTER_SCHEMA", ENGINE),
            "{case}: {:?}",
            codes(&tree)
        );
    }
}

#[test]
fn a_tools_program_is_a_path_inside_its_folder() {
    let tree = with_every_shape("shapes-program");
    swap(&tree, RUNTIME, "program: bin/tool", "program: \"../tool\"");
    assert!(
        has(&tree, "C01_FRONTMATTER_SCHEMA", RUNTIME),
        "{:?}",
        codes(&tree)
    );
}

/// A recipe of one variant whose one step is `step`, for the shapes no fixture recipe carries.
fn recipe_of(step: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "schema": "ever-fire/recipe@1",
        "id": "engine.example/install",
        "subject": "engine.example",
        "verb": "install",
        "summary": "A recipe written by a test.",
        "variants": [{
            "id": "any",
            "when": { "fact": "os.family", "eq": "linux" },
            "priority": 50,
            "provenance": {
                "status": "derived",
                "derived_from": [{ "url": "https://example.org/x", "read": "2026-11-01" }]
            },
            "steps": [step],
            "rollback": "auto"
        }]
    })
}

#[test]
fn an_environment_states_its_interpreter_and_where_it_is_or_neither() {
    let schemas = kb::schemas::get();
    let step = |more: serde_json::Value| {
        let mut step = serde_json::json!({
            "id": "env", "kind": "py_env", "env": "example", "python": "3.12",
            "lock": "example.lock", "tool": "example.tool"
        });
        for (key, value) in more.as_object().unwrap() {
            step[key] = value.clone();
        }
        recipe_of(step)
    };
    let valid = |more| schemas.is_valid("recipe.schema.json", &step(more));
    assert!(valid(serde_json::json!({})));
    assert!(valid(serde_json::json!({
        "interpreter": "example.interpreter", "interpreter_bin": "python/bin/python3.12"
    })));
    assert!(!valid(
        serde_json::json!({ "interpreter": "example.interpreter" })
    ));
    assert!(!valid(
        serde_json::json!({ "interpreter_bin": "python/bin/python3.12" })
    ));
    for path in [
        "/usr/bin/python3",
        "../python3",
        "bin/{python}",
        "bin//python3",
        "",
    ] {
        assert!(
            !valid(
                serde_json::json!({ "interpreter": "example.interpreter", "interpreter_bin": path })
            ),
            "{path}"
        );
    }
}

#[test]
fn an_interpreter_that_is_unpacked_states_an_archive_format() {
    // The interpreter is the one pin of a `py_env` step that Fire unpacks, so it is the one whose
    // format must be an archive's: here it is a plain model file.
    let tree = with_every_shape("shapes-interpreter-format");
    append(
        &tree,
        PINS,
        "
- id: example.lock
  kind: python-lock
  urls: [\"https://example.org/releases/download/b100/example.lock\"]
  bytes: 2048
  sha256: \"8888888888888888888888888888888888888888888888888888888888888888\"
  licence: MIT
  restricted: none
  requires_acceptance: false
  gated: false
  supply_chain: locked-wheels
  format: txt
",
    );
    swap(
        &tree,
        INSTALL,
        "      - { id: get-over, kind: fetch, artifact: example.engine.linux-arm64 }",
        "      - { id: get-over, kind: fetch, artifact: example.engine.linux-arm64 }
      - { id: get-lock, kind: fetch, artifact: example.lock }
      - { id: get-interpreter, kind: fetch, artifact: example-model-1b.config }
      - { id: env, kind: py_env, env: example, python: \"3.12\", lock: example.lock, tool: example.engine.linux-arm64, interpreter: example-model-1b.config, interpreter_bin: bin/python3 }",
    );
    assert!(
        has(&tree, "C06_UNPACK_FORMAT", INSTALL),
        "{:?}",
        codes(&tree)
    );

    // The same step on an archive is not refused for its format.
    let tree = with_every_shape("shapes-interpreter-archive");
    append(
        &tree,
        PINS,
        "
- id: example.lock
  kind: python-lock
  urls: [\"https://example.org/releases/download/b100/example.lock\"]
  bytes: 2048
  sha256: \"8888888888888888888888888888888888888888888888888888888888888888\"
  licence: MIT
  restricted: none
  requires_acceptance: false
  gated: false
  supply_chain: locked-wheels
  format: txt
",
    );
    swap(
        &tree,
        INSTALL,
        "      - { id: get-over, kind: fetch, artifact: example.engine.linux-arm64 }",
        "      - { id: get-over, kind: fetch, artifact: example.engine.linux-arm64 }
      - { id: get-lock, kind: fetch, artifact: example.lock }
      - { id: env, kind: py_env, env: example, python: \"3.12\", lock: example.lock, tool: example.engine.linux-arm64, interpreter: example.engine.linux-arm64, interpreter_bin: bin/python3 }",
    );
    assert!(
        !has(&tree, "C06_UNPACK_FORMAT", INSTALL),
        "{:?}",
        codes(&tree)
    );
}

#[test]
fn a_container_states_its_shared_memory_in_whole_mebibytes() {
    let schemas = kb::schemas::get();
    let definition = |container: serde_json::Value| {
        serde_json::json!({ "service": {
            "id": "example-container",
            "lifecycle": "managed",
            "exec": { "container": container },
            "ready": [{ "http": { "method": "GET", "path": "/health" }, "expect": { "status": 200 }, "timeout_s": 60 }],
            "stop": { "signal": "term", "grace_s": 10 },
            "restart": { "policy": "never" },
            "hardening": { "self_update": "off", "network": "none" },
            "api": { "adapter": "passthrough", "routes": ["chat"], "auth": "none" }
        }})
    };
    let valid = |container| schemas.is_valid("service.schema.json", &definition(container));
    assert!(valid(
        serde_json::json!({ "image": "example.image", "port": 8000 })
    ));
    assert!(valid(
        serde_json::json!({ "image": "example.image", "port": 8000, "shm_mib": 8192 })
    ));
    for size in [
        serde_json::json!(0),
        serde_json::json!(1_048_577),
        serde_json::json!(1.5),
        serde_json::json!("8g"),
    ] {
        assert!(
            !valid(serde_json::json!({ "image": "example.image", "port": 8000, "shm_mib": size })),
            "{size}"
        );
    }
}

/// The base tree with its example service handed the secret in a settings file (K18, R-K18-3).
fn with_a_settings_file(name: &str) -> std::path::PathBuf {
    let tree = base_copy(name);
    swap(
        &tree,
        SERVICE,
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\" }",
        "    key_file: { text_before: \"api-key: \", name_ends: \".yaml\" }",
    );
    swap(
        &tree,
        SERVICE,
        "\"--sequences\", \"{sequences}\"]",
        "\"--sequences\", \"{sequences}\", \"--config\", \"{upstream_key_file}\"]",
    );
    tree
}

#[test]
fn a_settings_file_that_holds_the_secret_validates_and_reaches_the_index() {
    let tree = with_a_settings_file("shapes-key-file");
    assert!(codes(&tree).is_empty(), "{:?}", codes(&tree));

    let out = temp_dir("shapes-key-file-out");
    let compiled = compile(&tree, "edge", &out, 7);
    let archive = std::fs::read(&compiled.bundle_path).unwrap();
    let unpacked = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let services: serde_json::Value =
        serde_json::from_slice(&unpacked["index/services.json"]).unwrap();
    let forms: Vec<_> = services["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|service| service.pointer("/service/exec/key_file"))
        .collect();
    let form = serde_json::json!({ "text_before": "api-key: ", "name_ends": ".yaml" });
    assert_eq!(forms, [&form]);
}

#[test]
fn a_settings_file_is_one_line_before_the_secret_and_a_plain_ending() {
    for (case, form) in [
        (
            "line-break",
            "{ text_before: \"a: 1\\nkey: \", name_ends: \".yaml\" }",
        ),
        (
            "carriage-return",
            "{ text_before: \"key: \\r\", name_ends: \".yaml\" }",
        ),
        (
            "brace",
            "{ text_before: \"key: {port}\", name_ends: \".yaml\" }",
        ),
        (
            "not-ascii",
            "{ text_before: \"clé: \", name_ends: \".yaml\" }",
        ),
        ("no-text", "{ text_before: \"\", name_ends: \".yaml\" }"),
        (
            "folder",
            "{ text_before: \"key: \", name_ends: \"/../x.yaml\" }",
        ),
        ("no-dot", "{ text_before: \"key: \", name_ends: \"yaml\" }"),
        ("no-ending", "{ text_before: \"key: \" }"),
        (
            "more",
            "{ text_before: \"key: \", name_ends: \".yaml\", text_after: \"x\" }",
        ),
    ] {
        let tree = with_a_settings_file(&format!("shapes-key-file-{case}"));
        swap(
            &tree,
            SERVICE,
            "{ text_before: \"api-key: \", name_ends: \".yaml\" }",
            form,
        );
        assert!(
            has(&tree, "C01_DATA_SCHEMA", SERVICE),
            "{case}: {:?}",
            codes(&tree)
        );
    }
}

#[test]
fn a_settings_file_no_argument_names_is_refused() {
    let tree = with_a_settings_file("shapes-key-file-unnamed");
    swap(
        &tree,
        SERVICE,
        "\"--config\", \"{upstream_key_file}\"",
        "\"--config\", \"settings.yaml\"",
    );
    assert!(has(&tree, "C02_SERVICE_REF", SERVICE), "{:?}", codes(&tree));
}

#[test]
fn whether_a_runtime_gives_a_container_the_cards_is_a_fact_a_variant_can_ask() {
    let tree = with_every_shape("shapes-gpu-vendors");
    swap(
        &tree,
        INSTALL,
        "        - { fact: os.arch, eq: x86_64 }",
        "        - { fact: os.arch, eq: x86_64 }
        - { fact: os.container.gpu_vendors, has: nvidia }",
    );
    assert!(codes(&tree).is_empty(), "{:?}", codes(&tree));

    // A vendor the fact table does not know is no value of the fact.
    let tree = with_every_shape("shapes-gpu-vendors-unknown");
    swap(
        &tree,
        INSTALL,
        "        - { fact: os.arch, eq: x86_64 }",
        "        - { fact: os.arch, eq: x86_64 }
        - { fact: os.container.gpu_vendors, has: somebody }",
    );
    assert!(has(&tree, "C04_ENUM_VALUE", INSTALL), "{:?}", codes(&tree));
}
