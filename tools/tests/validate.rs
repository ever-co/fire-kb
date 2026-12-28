//! `kb validate` over the fixtures: the valid base is clean, every invalid overlay fails with its
//! code, and the three rejections of the M0 exit demo hold through the CLI.

mod common;

use std::process::Command;

use common::*;
use kb::findings::Severity;

#[test]
fn valid_base_is_clean() {
    let tree = base_copy("valid");
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let problems: Vec<_> = report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .collect();
    assert!(problems.is_empty(), "{}", report.to_text());
    // Computed classes: the driver's package step is S3, the engine's recipes S1.
    let classes: Vec<(String, &str)> = report
        .safety
        .iter()
        .map(|r| (r.id.clone(), r.class.as_str()))
        .collect();
    assert!(classes.contains(&("driver.other.linux/update".into(), "S3")));
    assert!(classes.contains(&("engine.example/install".into(), "S1")));
}

#[test]
fn what_a_local_tool_writes_into_the_checkout_is_stepped_over() {
    // A contributor's checkout holds the build output of the tools, a bundle compiled in place,
    // and the code-knowledge graph. None of it can reach a bundle, because all of it is ignored
    // by git, and reporting every one of those files as a stray outside the layout buries the
    // findings that matter under several hundred that do not.
    let tree = base_copy("local-output");
    for (folder, file) in [
        ("tools/target", "debug/kb.exe"),
        ("out", "kb-1-edge-1.tar.zst"),
        ("graphify-out", "graph.json"),
    ] {
        let path = tree.join(folder).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not knowledge").unwrap();
    }

    // The knowledge base records why its content is the way it is, next to the content, in the
    // same place the tools do.
    std::fs::write(
        tree.join("DECISIONS.md"),
        "# Decisions\n\nWhy things are as they are.\n",
    )
    .unwrap();

    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let strays: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_UNEXPECTED_FILE")
        .collect();
    assert!(
        strays.is_empty(),
        "a local tool's own output was read as knowledge: {strays:?}"
    );
    let problems: Vec<_> = report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .collect();
    assert!(problems.is_empty(), "{}", report.to_text());
}

/// A form's part sent from a file (K07, D-K07-41): the file resolves beside the subject, in a
/// recipe's check and in a proof alike, and a missing one is named at the part that names it.
#[test]
fn a_forms_text_file_resolves_beside_the_subject() {
    let tree = base_copy("text-ref-missing");
    for file in [
        "engines/media/recipes/serve.yaml",
        "engines/media/service.yaml",
    ] {
        let path = tree.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("proof/prompt.txt"), "{file}");
        std::fs::write(&path, text.replace("proof/prompt.txt", "proof/absent.txt")).unwrap();
    }
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    for file in [
        "engines/media/recipes/serve.yaml",
        "engines/media/service.yaml",
    ] {
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "C05_UNRESOLVED_REF"
                    && f.file == file
                    && f.message.contains("engines/media/proof/absent.txt")
                    && f.line.is_some_and(|l| l > 1)),
            "{file}: {}",
            report.to_text()
        );
    }
    // The file nothing names any more is not shipped, and says so.
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C05_UNUSED_FILE" && f.file == "engines/media/proof/prompt.txt"),
        "{}",
        report.to_text()
    );
}

/// A form's part sent from a file that is not UTF-8, or that holds a NUL anywhere (K07,
/// D-K07-41): refused at the part. The bytes are written here, not committed, so that a diff of
/// the repository stays text.
#[test]
fn a_forms_text_file_that_is_not_text_is_refused() {
    // A NUL past the part of a file the loader looks at for one is still a NUL.
    let mut late_nul = vec![b'a'; 9000];
    late_nul.push(0);
    for (case, bytes) in [
        ("not-utf8", vec![b'a', b' ', 0xff, 0xfe]),
        ("late-nul", late_nul),
    ] {
        let tree = base_copy(&format!("text-ref-{case}"));
        std::fs::write(tree.join("engines/media/proof/prompt.txt"), bytes).unwrap();
        let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
        for file in [
            "engines/media/recipes/serve.yaml",
            "engines/media/service.yaml",
        ] {
            assert!(
                report
                    .findings
                    .iter()
                    .any(|f| f.code == "C05_TEXT_REF_NOT_TEXT"
                        && f.severity == Severity::Error
                        && f.file == file
                        && f.line.is_some_and(|l| l > 1)),
                "{case} {file}: {}",
                report.to_text()
            );
        }
    }
}

#[test]
fn every_invalid_fixture_fails_with_its_code() {
    let names = case_names();
    assert!(
        names.len() >= 36,
        "expected one fixture per check, found {}",
        names.len()
    );
    let mut failures = Vec::new();
    for name in names {
        let case = invalid_case(&name);
        let base = case.base.then(|| base_copy(&format!("{name}-base")));
        let report =
            kb::checks::validate(&case.tree, &options(case.denylist.as_deref(), base)).unwrap();
        for code in &case.codes {
            let hit = report
                .findings
                .iter()
                .find(|f| f.code == code.as_str() && f.severity == Severity::Error);
            match hit {
                None => failures.push(format!(
                    "{name}: expected error {code}\n{}",
                    report.to_text()
                )),
                Some(f) if f.file.is_empty() => {
                    failures.push(format!("{name}: {code} has no file"))
                }
                Some(_) => {}
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// The ladder checks point at the label that is off the ladder, in the file that names it: the
/// floor in the policy, the build in the model entry.
#[test]
fn ladder_findings_point_at_the_label() {
    for (name, code, file) in [
        (
            "c05-floor-not-on-ladder",
            "C05_FLOOR_NOT_ON_LADDER",
            "policy/intents.yaml",
        ),
        (
            "c05-quant-not-on-ladder",
            "C05_QUANT_NOT_ON_LADDER",
            "models/example-family/example-model-1b.md",
        ),
        (
            "c05-no-quant-ladder",
            "C05_NO_QUANT_LADDER",
            "policy/intents.yaml",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hits: Vec<_> = report.findings.iter().filter(|f| f.code == code).collect();
        assert_eq!(hits.len(), 1, "{name}: {}", report.to_text());
        assert_eq!(hits[0].file, file, "{name}");
        assert!(hits[0].line.is_some_and(|l| l > 1), "{name}: {:?}", hits[0]);
    }
}

/// Two rows that answer for one card (K14, D-K14-11): one finding, on the second row, naming the
/// id they share and both rows. The id only the first row names is not reported.
#[test]
fn a_card_overlap_names_the_id_and_both_rows() {
    let case = invalid_case("c05-card-overlap");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let hits: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_CARD_OVERLAP")
        .collect();
    assert_eq!(hits.len(), 1, "{}", report.to_text());
    let f = hits[0];
    assert_eq!(f.file, "classes/cards.yaml");
    assert!(f.line.is_some_and(|l| l > 4), "{f:?}");
    for part in [
        "ffff:0003",
        "Example Card 8",
        "Example Card 12",
        "ranges meet",
    ] {
        assert!(f.message.contains(part), "{part}: {}", f.message);
    }
}

/// A card row's two other checks say which figure is wrong and what it should agree with.
#[test]
fn card_findings_say_what_does_not_hold() {
    for (name, code, parts) in [
        (
            "c01-card-range",
            "C01_CARD_RANGE",
            ["Example Card 8", "no memory size"],
        ),
        ("c01-card-bandwidth", "C01_CARD_BANDWIDTH", ["242", "(224)"]),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hits: Vec<_> = report.findings.iter().filter(|f| f.code == code).collect();
        assert_eq!(hits.len(), 1, "{name}: {}", report.to_text());
        assert_eq!(hits[0].file, "classes/cards.yaml", "{name}");
        for part in parts {
            assert!(
                hits[0].message.contains(part),
                "{name}: {part}: {}",
                hits[0].message
            );
        }
    }
}

/// A model entry with no intents policy beside it is not checked against a ladder that does not
/// exist: the check reads floors and builds against the ladder, and without the policy there is
/// neither floor nor ladder.
#[test]
fn no_policy_means_no_ladder_check() {
    let tree = base_copy("no-intents");
    std::fs::remove_file(tree.join("policy").join("intents.yaml")).unwrap();
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let problems: Vec<_> = report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .collect();
    assert!(problems.is_empty(), "{}", report.to_text());
}

/// The processor's margin kept twice is reported once, at the `headroom` of the thresholds policy,
/// and names the class rule that already keeps it.
#[test]
fn the_processor_margin_finding_points_at_the_headroom_and_names_the_rule() {
    let case = invalid_case("c05-processor-margin-twice");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let hits: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_PROCESSOR_MARGIN_TWICE")
        .collect();
    assert_eq!(hits.len(), 1, "{}", report.to_text());
    assert_eq!(hits[0].file, "policy/thresholds.yaml");
    assert!(hits[0].line.is_some_and(|l| l > 1), "{:?}", hits[0]);
    assert!(hits[0].message.contains("`cpu`"), "{}", hits[0].message);
    assert!(
        hits[0].message.contains("classes/rules.yaml"),
        "{}",
        hits[0].message
    );
}

/// Only the double count fails. A processor rule that keeps nothing, a policy with nothing to keep
/// beside a card, and a tree with no headroom or no class rules are each an author's stated
/// choice, and none of them subtracts one margin twice.
#[test]
fn a_margin_that_is_kept_once_is_not_reported() {
    let without_the_key = "# Synthetic test fixture (not KB content).\n\
        large_download_bytes: 4294967296\n\
        headroom: { vram_gib: 1, ram_gib: 2 }\n\
        sources:\n  - { url: \"https://example.org/thresholds\", read: 2026-11-01 }\n\
        reviewed: 2026-11-01\n";
    let clean = |tree: &std::path::Path| {
        let report = kb::checks::validate(tree, &options(None, None)).unwrap();
        let problems: Vec<_> = report
            .findings
            .sorted()
            .into_iter()
            .filter(|f| f.severity != Severity::Notice)
            .collect();
        assert!(problems.is_empty(), "{}", report.to_text());
    };

    // The class rule keeps nothing on the processor path: the planner's margin is the only one.
    let tree = base_copy("processor-rule-keeps-nothing");
    std::fs::write(tree.join("policy").join("thresholds.yaml"), without_the_key).unwrap();
    let rules = tree.join("classes").join("rules.yaml");
    let text = std::fs::read_to_string(&rules).unwrap();
    assert!(text.contains(", minus_max: { gib: 4, percent: 15 }"));
    std::fs::write(
        &rules,
        text.replace(", minus_max: { gib: 4, percent: 15 }", ""),
    )
    .unwrap();
    clean(&tree);

    // Nothing is kept beside a card, so nothing is kept a second time on the processor path.
    let tree = base_copy("nothing-beside-a-card");
    std::fs::write(
        tree.join("policy").join("thresholds.yaml"),
        without_the_key.replace("ram_gib: 2", "ram_gib: 0"),
    )
    .unwrap();
    clean(&tree);

    // No headroom at all: there is no planner margin to count twice.
    let tree = base_copy("no-headroom");
    std::fs::write(
        tree.join("policy").join("thresholds.yaml"),
        without_the_key.replace("headroom: { vram_gib: 1, ram_gib: 2 }\n", ""),
    )
    .unwrap();
    clean(&tree);
}

/// The margin of shared memory kept twice is reported at the `headroom` of the thresholds policy
/// and names the class rule that already keeps it, and only that rule: the rule for a card's own
/// memory keeps a margin too, and that one is a designed stack with `vram_gib`.
#[test]
fn the_unified_margin_finding_names_the_shared_rule_and_not_the_cards_own() {
    let case = invalid_case("c05-unified-margin-twice");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let hits: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_UNIFIED_MARGIN_TWICE")
        .collect();
    assert_eq!(hits.len(), 1, "{}", report.to_text());
    assert_eq!(hits[0].file, "policy/thresholds.yaml");
    assert!(hits[0].line.is_some_and(|l| l > 1), "{:?}", hits[0]);
    assert!(hits[0].message.contains("`shared`"), "{}", hits[0].message);
    assert!(!hits[0].message.contains("`card`"), "{}", hits[0].message);
    assert!(
        hits[0].message.contains("classes/rules.yaml"),
        "{}",
        hits[0].message
    );
    // The processor's margin is stated in that tree, so its own finding stays away.
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code == "C05_PROCESSOR_MARGIN_TWICE"),
        "{}",
        report.to_text()
    );
}

/// Only the omission fails for shared memory too. The same tree with the key stated, at nothing or
/// at something, and the same tree with a shared rule that keeps nothing, are an author's choice.
#[test]
fn a_shared_margin_that_is_stated_or_kept_once_is_not_reported() {
    let clean = |tree: &std::path::Path| {
        let report = kb::checks::validate(tree, &options(None, None)).unwrap();
        let problems: Vec<_> = report
            .findings
            .sorted()
            .into_iter()
            .filter(|f| f.severity != Severity::Notice)
            .collect();
        assert!(problems.is_empty(), "{}", report.to_text());
    };
    let without = "headroom: { vram_gib: 1, processor_gib: 0, ram_gib: 2 }";

    for stated in ["unified_gib: 0", "unified_gib: 1.5"] {
        let case = invalid_case("c05-unified-margin-twice");
        let thresholds = case.tree.join("policy").join("thresholds.yaml");
        let text = std::fs::read_to_string(&thresholds).unwrap();
        assert!(text.contains(without));
        std::fs::write(
            &thresholds,
            text.replace(
                without,
                &format!("headroom: {{ vram_gib: 1, {stated}, processor_gib: 0, ram_gib: 2 }}"),
            ),
        )
        .unwrap();
        clean(&case.tree);
    }

    // The shared rule keeps nothing: the planner's margin is the only one, whichever key it is.
    let case = invalid_case("c05-unified-margin-twice");
    let rules = case.tree.join("classes").join("rules.yaml");
    let text = std::fs::read_to_string(&rules).unwrap();
    let keeping = "value: { from: \"gpus[best].shared_memory_bytes\", minus_gib: 4 }";
    assert!(text.contains(keeping));
    std::fs::write(
        &rules,
        text.replace(
            keeping,
            "value: { from: \"gpus[best].shared_memory_bytes\" }",
        ),
    )
    .unwrap();
    clean(&case.tree);
}

/// A parameter says which fact it reads, a reference is a declared parameter or a named built-in,
/// and a value is a literal or one whole parameter. Each refusal names the file and the line, and
/// says in its message what is wrong: a fixture that failed for another reason would pass the
/// test of codes alone.
#[test]
fn parameter_and_reference_findings_say_what_and_where() {
    const SERVE: &str = "engines/example/recipes/serve.yaml";
    const INSTALL: &str = "engines/example/recipes/install.yaml";
    for (name, code, file, says) in [
        (
            "c02-param-no-fact",
            "C02_PARAM_NO_FACT",
            SERVE,
            "/params/context",
        ),
        (
            "c02-param-fact-unknown",
            "C04_UNKNOWN_FACT",
            SERVE,
            "`plan.window`",
        ),
        (
            "c02-param-fact-type",
            "C02_PARAM_FACT",
            SERVE,
            "not a whole number",
        ),
        (
            "c02-param-fact-source",
            "C02_PARAM_FACT",
            SERVE,
            "`from: profile`",
        ),
        (
            "c02-param-fact-per-card",
            "C02_PARAM_FACT",
            SERVE,
            "`gpus[any]`",
        ),
        (
            "c02-param-fact-on-answer",
            "C02_RECIPE_SCHEMA",
            SERVE,
            "/params/model",
        ),
        (
            "c02-param-fact-with-default",
            "C02_RECIPE_SCHEMA",
            SERVE,
            "/params/context",
        ),
        (
            "c02-ref-param-from-answer",
            "C02_RECIPE_SCHEMA",
            SERVE,
            "/params/model_path",
        ),
        (
            "c02-path-param-no-default",
            "C02_RECIPE_SCHEMA",
            INSTALL,
            "/params/engine_dir",
        ),
        (
            "c02-builtin-ref-unknown",
            "C02_BUILTIN_REF",
            INSTALL,
            "`{pin.pinned}` is not a reference",
        ),
        (
            "c02-builtin-ref-not-stated",
            "C02_BUILTIN_REF",
            INSTALL,
            "does not state",
        ),
        (
            "c02-builtin-ref-outside-path",
            "C02_BUILTIN_REF",
            INSTALL,
            "outside a path",
        ),
        (
            "c02-env-concat",
            "C02_ARGV_CONCAT",
            INSTALL,
            "environment value",
        ),
        (
            "c02-conditional-mixed",
            "C02_ARGV_CONCAT",
            INSTALL,
            "conditional element",
        ),
        (
            "c02-argv-concat",
            "C02_ARGV_CONCAT",
            INSTALL,
            "argv element",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == code && f.message.contains(says));
        let Some(hit) = hit else {
            panic!("{name}: no {code} saying `{says}`\n{}", report.to_text());
        };
        assert_eq!(hit.file, file, "{name}");
        assert!(hit.line.is_some_and(|l| l > 1), "{name}: {hit:?}");
    }
}

/// The refusals that hold a service definition, a pin, a capture, a template and an engine's
/// routes to what a reader may assume. Each names its file and says what is wrong.
#[test]
fn service_pin_and_step_findings_say_what_and_where() {
    const SERVE: &str = "engines/example/recipes/serve.yaml";
    const INSTALL: &str = "engines/example/recipes/install.yaml";
    const SERVICE: &str = "engines/example/service.yaml";
    const ADAPTER: &str = "engines/example/adapter.yaml";
    const PINS: &str = "artifacts/example.yaml";
    const ROWS: &str = "results/rows/example/2026-11.jsonl";
    for (name, code, file, says) in [
        (
            "c02-capture-substituted",
            "C02_CAPTURE",
            INSTALL,
            "`{build}` names a captured value",
        ),
        (
            "c02-capture-param-name",
            "C02_CAPTURE",
            INSTALL,
            "has the name of a parameter",
        ),
        (
            "c02-capture-assert-elsewhere",
            "C02_CAPTURE",
            INSTALL,
            "this step does not capture",
        ),
        (
            "c02-template-placeholder",
            "C02_TEMPLATE_PLACEHOLDER",
            INSTALL,
            "`{mode}` is neither",
        ),
        (
            "c02-template-brace",
            "C02_TEMPLATE_PLACEHOLDER",
            INSTALL,
            "opens no placeholder",
        ),
        (
            "c02-write-file-no-format",
            "C02_RECIPE_SCHEMA",
            INSTALL,
            "format",
        ),
        (
            "c06-unpack-not-archive",
            "C06_UNPACK_FORMAT",
            INSTALL,
            "the format `gguf`",
        ),
        (
            "c06-archive-no-format",
            "C06_PIN_INCOMPLETE",
            PINS,
            "format",
        ),
        (
            "c06-unpacked-size-not-archive",
            "C01_DATA_SCHEMA",
            PINS,
            "/2",
        ),
        (
            "c06-pin-not-stated",
            "C06_PIN_NOT_STATED",
            PINS,
            "does not state `gated`",
        ),
        (
            "c02-expect-eq-mixed",
            "C02_RECIPE_SCHEMA",
            SERVE,
            "/expect/json/eq",
        ),
        (
            "c02-expect-eq-undeclared",
            "C02_UNTYPED_PARAM",
            SERVE,
            "`{window}`",
        ),
        (
            "c02-artifact-param-unbounded",
            "C02_ARTIFACT_PARAM",
            SERVE,
            "cannot be counted",
        ),
        (
            "c02-plan-sequences-not-applied",
            "C02_PLAN_FACT_NOT_APPLIED",
            SERVE,
            "plan.sequences",
        ),
        (
            "c02-plan-context-not-applied",
            "C02_PLAN_FACT_NOT_APPLIED",
            SERVE,
            "plan.context",
        ),
        (
            "c02-service-no-port",
            "C02_SERVICE_REF",
            SERVICE,
            "never uses `{port}`",
        ),
        (
            "c02-service-key-as-argument",
            "C02_SERVICE_REF",
            SERVICE,
            "never as an argument",
        ),
        (
            "c02-service-auth-not-presented",
            "C02_SERVICE_AUTH",
            SERVICE,
            "states `auth: none`",
        ),
        (
            "c02-service-auth-without-key",
            "C02_SERVICE_AUTH",
            SERVICE,
            "no credential",
        ),
        (
            "c02-reserved-param-name",
            "C02_RESERVED_NAME",
            SERVE,
            "`upstream_key`",
        ),
        (
            "c02-service-param-not-the-registering-recipes",
            "C02_UNTYPED_PARAM",
            SERVICE,
            "`{engine_dir}` is not a parameter of `engine.example/serve`",
        ),
        (
            "c05-service-of-another-subject",
            "C05_UNRESOLVED_REF",
            SERVE,
            "runtimes/example-runtime",
        ),
        (
            "c01-service-no-ready-timeout",
            "C01_DATA_SCHEMA",
            SERVICE,
            "timeout_s",
        ),
        (
            "c01-service-no-grace",
            "C01_DATA_SCHEMA",
            SERVICE,
            "grace_s",
        ),
        (
            "c01-service-no-restart-limit",
            "C01_DATA_SCHEMA",
            SERVICE,
            "max_in_10_min",
        ),
        (
            "c01-service-self-update",
            "C01_DATA_SCHEMA",
            SERVICE,
            "/service/hardening/self_update",
        ),
        (
            "c01-service-no-hardening",
            "C01_DATA_SCHEMA",
            SERVICE,
            "hardening",
        ),
        ("c01-service-no-auth", "C01_DATA_SCHEMA", SERVICE, "auth"),
        (
            "c01-row-figure-without-source",
            "C01_DATA_SCHEMA",
            ROWS,
            "/process/source",
        ),
        (
            "c05-routes-disagree",
            "C05_ROUTES_DISAGREE",
            SERVICE,
            "repeats it exactly",
        ),
        (
            "c05-no-adapter",
            "C05_NO_ADAPTER",
            SERVICE,
            "no adapter.yaml",
        ),
        (
            "c05-route-not-offered",
            "C05_ROUTE_NOT_OFFERED",
            ADAPTER,
            "`embeddings`",
        ),
        (
            "c02-model-id-from-answer",
            "C02_RECIPE_SCHEMA",
            SERVE,
            "/params/model_name",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == code && f.message.contains(says));
        let Some(hit) = hit else {
            panic!("{name}: no {code} saying `{says}`\n{}", report.to_text());
        };
        assert_eq!(hit.file, file, "{name}");
        assert!(hit.line.is_some(), "{name}: {hit:?}");
    }
}

/// A pattern's braces are the pattern's own: a quantifier is not read as a reference.
#[test]
fn a_patterns_braces_are_not_references() {
    let case = invalid_case("c02-capture-substituted");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    assert!(
        !report.findings.iter().any(|f| f.message.contains("`{3}`")),
        "{}",
        report.to_text()
    );
}

fn clean(tree: &std::path::Path) {
    let report = kb::checks::validate(tree, &options(None, None)).unwrap();
    let problems: Vec<_> = report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .collect();
    assert!(problems.is_empty(), "{}", report.to_text());
}

fn rewrite(tree: &std::path::Path, rel: &str, old: &str, new: &str) {
    let path = tree.join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches(old).count(), 1, "`{old}` in {rel}");
    std::fs::write(&path, text.replace(old, new)).unwrap();
}

/// A row a person shared carries CC BY 4.0, and its coefficients
/// may name the prior of each figure or of none (K09, D-K09-1, D-K09-2).
#[test]
fn a_shared_row_under_its_licence_with_coefficients_is_accepted() {
    let tree = base_copy("shared-row");
    let rows = "results/rows/example/2026-11.jsonl";
    rewrite(
        &tree,
        rows,
        r#""source":"ours","source_url":null,"licence":"CC0-1.0""#,
        r#""source":"user-shared","source_url":null,"licence":"CC-BY-4.0""#,
    );
    // A figure with no applying prior is stated without an entry.
    rewrite(
        &tree,
        rows,
        r#""bandwidth_fraction":0.382,"priors""#,
        r#""bandwidth_fraction":0.382,"pp_reference_tps":250.5,"priors""#,
    );
    clean(&tree);
}

/// A file written from a template: the format is stated, the template's placeholders are the
/// step's own values and the recipe's parameters, and a literal brace is doubled.
#[test]
fn a_template_with_declared_placeholders_and_a_format_is_accepted() {
    let tree = base_copy("write-file");
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }\n",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }\n      - { id: configure, kind: write_file, template: templates/settings.json, format: json, params: { threads: 4, mode: quiet }, dest: \"{engine_dir}/settings.json\" }\n",
    );
    let template = tree.join("engines/example/templates/settings.json");
    std::fs::create_dir_all(template.parent().unwrap()).unwrap();
    std::fs::write(
        &template,
        "{{ \"threads\": {threads}, \"home\": \"{engine_dir}\", \"mode\": \"{mode}\" }}\n",
    )
    .unwrap();
    clean(&tree);
}

/// An engine that serves one sequence at a time has no number of sequences to be told; every
/// other engine has. The exemption is the article's statement, not the recipe's.
#[test]
fn an_engine_that_serves_one_sequence_at_a_time_is_not_told_how_many() {
    let case = invalid_case("c02-plan-sequences-not-applied");
    rewrite(
        &case.tree,
        "engines/example/article.md",
        "batching: slots",
        "batching: none",
    );
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    assert!(
        !report.findings.has_code("C02_PLAN_FACT_NOT_APPLIED"),
        "{}",
        report.to_text()
    );
    // The context is asked of every engine, whatever it says about batching.
    let case = invalid_case("c02-plan-context-not-applied");
    rewrite(
        &case.tree,
        "engines/example/article.md",
        "batching: slots",
        "batching: none",
    );
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    assert!(
        report.findings.has_code("C02_PLAN_FACT_NOT_APPLIED"),
        "{}",
        report.to_text()
    );
}

/// The four shapes Fire carries for the M4 families (specs/K01-m4-families R-K01-1 … R-K01-4): a
/// program per system, a variant's backend, a second archive into the same folder, and an option
/// with its value passed only when a plan splits a model.
#[test]
fn the_shapes_of_a_program_per_system_a_backend_a_second_archive_and_a_split_are_accepted() {
    let tree = base_copy("m4-shapes");
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "    bin: \"{engine_dir}/example-server\"\n",
        "    bin: { linux: \"{engine_dir}/example-server\", windows: \"{engine_dir}/example-server.exe\" }\n",
    );
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "\"--sequences\", \"{sequences}\"]",
        "\"--sequences\", \"{sequences}\", { if: split, then: \"--layers\" }, { if: split, then: \"{layers}\" }]",
    );
    rewrite(
        &tree,
        "engines/example/recipes/serve.yaml",
        "  port: { type: ref, ref: port, from: plan }\n",
        "  port: { type: ref, ref: port, from: plan }\n  layers: { type: int, range: { min: 0, max: 1024 }, from: plan, fact: plan.layers_on_device }\n  split: { type: bool, from: plan, fact: plan.split }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }\n",
        "      - { id: get-runtime, kind: fetch, artifact: example.engine.linux-arm64 }\n      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, also: [example.engine.linux-arm64], dest: \"{engine_dir}\" }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "  - id: linux-x64\n    when:\n",
        "  - id: linux-x64\n    backend: cpu\n    when:\n",
    );
    clean(&tree);

    // A conditional element that adds an undeclared parameter is refused as any argument is.
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "{ if: split, then: \"{layers}\" }",
        "{ if: split, then: \"{layer_count}\" }",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        report.findings.has_code("C02_UNTYPED_PARAM"),
        "{}",
        report.to_text()
    );
}

/// Fire's wave-3 shapes (specs/K03-m4-devices; Fire's F04 §12a, F10 §10.2): a device selector per
/// backend, a serve variant's backend, a word found in one of several members, and a further
/// archive's one folder unpacked into a folder of the destination.
#[test]
fn the_shapes_of_a_device_selector_a_word_check_and_a_runtime_folder_are_accepted() {
    let tree = base_copy("m4-devices");
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "  memory_claim: planner\n",
        "  memory_claim: planner\n  devices:\n    vulkan: { order: loader, identifier: vulkan_index, env: EXAMPLE_VISIBLE_DEVICES }\n    cuda13: { order: runtime, identifier: uuid, env: CUDA_VISIBLE_DEVICES }\n    metal: { order: single }\n    sycl: { order: platform, identifier: none }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/serve.yaml",
        "        expect: { status: 200, json: { path: \"choices[0].message.content\", non_empty: true } }\n",
        "        expect: { status: 200, json: { path: \"choices[0].message.content\", or_paths: [\"choices[0].message.reasoning_content\"], contains_any: [\"paris\", \"Paris\"] } }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }\n",
        "      - { id: get-runtime, kind: fetch, artifact: example.engine.linux-arm64 }\n      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, also: [example.engine.linux-arm64], also_into: \"{engine_dir}/example-{pin.build}\", dest: \"{engine_dir}\" }\n",
    );
    clean(&tree);

    // A selector's variable the definition also states is two values for one name.
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\" }\n",
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\", cuda_visible_devices: \"0\" }\n",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        report.findings.has_code("C02_DEVICE_ENV_TWICE"),
        "{}",
        report.to_text()
    );
}

/// What the schema refuses of the wave-3 shapes: `or_paths` without `contains_any`, two tests at
/// once, a parameter as a word, `also_into` without `also`, a selector that takes an id and names
/// no variable, and one device that names an identifier.
#[test]
fn the_wave_three_shapes_are_refused_out_of_their_rules() {
    let check = "        expect: { status: 200, json: { path: \"choices[0].message.content\", non_empty: true } }\n";
    for (rel, old, new, code) in [
        (
            "engines/example/recipes/serve.yaml",
            check,
            "        expect: { status: 200, json: { path: \"choices[0].message.content\", or_paths: [\"a.b\"], non_empty: true } }\n",
            "C02_RECIPE_SCHEMA",
        ),
        (
            "engines/example/recipes/serve.yaml",
            check,
            "        expect: { status: 200, json: { path: \"choices[0].message.content\", contains_any: [\"x\"], non_empty: true } }\n",
            "C02_RECIPE_SCHEMA",
        ),
        (
            "engines/example/recipes/serve.yaml",
            check,
            "        expect: { status: 200, json: { path: \"choices[0].message.content\", contains_any: [\"{context}\"] } }\n",
            "C02_RECIPE_SCHEMA",
        ),
        (
            "engines/example/recipes/install.yaml",
            "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, dest: \"{engine_dir}\" }\n",
            "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-x64, also_into: \"{engine_dir}/x\", dest: \"{engine_dir}\" }\n",
            "C02_RECIPE_SCHEMA",
        ),
        (
            "engines/example/service.yaml",
            "  memory_claim: planner\n",
            "  memory_claim: planner\n  devices: { cuda13: { order: runtime, identifier: uuid } }\n",
            "C01_DATA_SCHEMA",
        ),
        (
            "engines/example/service.yaml",
            "  memory_claim: planner\n",
            "  memory_claim: planner\n  devices: { metal: { order: single, identifier: none } }\n",
            "C01_DATA_SCHEMA",
        ),
        (
            "engines/example/service.yaml",
            "  memory_claim: planner\n",
            "  memory_claim: planner\n  devices: { gpu: { order: single } }\n",
            "C01_DATA_SCHEMA",
        ),
    ] {
        let tree = base_copy("m4-devices-refused");
        rewrite(&tree, rel, old, new);
        let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
        assert!(
            report.findings.has_code(code),
            "{new}\n{}",
            report.to_text()
        );
    }
}

/// The secret may also be handed over as a file: the path is an argument, the secret is not.
#[test]
fn a_secret_handed_over_as_a_file_is_accepted() {
    let tree = base_copy("key-file");
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "    env: { EXAMPLE_API_KEY: \"{upstream_key}\" }\n",
        "",
    );
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "\"--sequences\", \"{sequences}\"]",
        "\"--sequences\", \"{sequences}\", \"--api-key-file\", \"{upstream_key_file}\"]",
    );
    clean(&tree);
}

/// How busy the machine was while a measurement ran is a fact only then. A benchmark profile's
/// `require` reads it (the base tree does); nothing else may, and the refusal says why.
#[test]
fn the_load_is_read_by_a_benchmark_profile_and_by_nothing_else() {
    for (name, file) in [
        (
            "c04-load-outside-bench",
            "engines/example/recipes/install.yaml",
        ),
        (
            "c04-load-as-a-parameter",
            "engines/example/recipes/serve.yaml",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hits: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.code == "C04_LOAD_OUTSIDE_BENCH")
            .collect();
        assert_eq!(hits.len(), 1, "{name}: {}", report.to_text());
        assert_eq!(hits[0].file, file, "{name}");
        assert!(hits[0].line.is_some_and(|l| l > 1), "{name}: {:?}", hits[0]);
        assert!(
            hits[0].message.contains("benchmark profile"),
            "{}",
            hits[0].message
        );
    }
    // In an article, a class rule and the prior table too: none of them is a measurement.
    let tree = base_copy("load-in-an-article");
    rewrite(
        &tree,
        "engines/example/article.md",
        "  - when: { fact: summary.hardware_class, matches: \"^cpu\\\\.\" }",
        "  - when: { fact: load.cpu_other_percent, lte: 50 }",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        report.findings.has_code("C04_LOAD_OUTSIDE_BENCH"),
        "{}",
        report.to_text()
    );
}

/// The labels of how full a plan is (K14, D-K14-22): each defect of the list is one finding, on
/// the entry that has it, saying what a plan would then meet.
#[test]
fn fill_label_findings_point_at_the_entry() {
    for (name, part) in [
        ("c01-fill-labels-order", "`snug` is below 0.7"),
        ("c01-fill-labels-last", "the last entry `tight`"),
        ("c01-fill-labels-open-middle", "`snug` states no `below`"),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hits: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.code == "C01_FILL_LABELS")
            .collect();
        assert_eq!(hits.len(), 1, "{name}: {}", report.to_text());
        assert_eq!(hits[0].file, "policy/thresholds.yaml", "{name}");
        assert!(hits[0].line.is_some_and(|l| l > 1), "{name}: {:?}", hits[0]);
        assert!(
            hits[0].message.contains(part),
            "{name}: {}",
            hits[0].message
        );
    }
}

/// The fixed cost per token is a word of the prior table (K14, D-K14-15, D-K14-16). A row of it
/// states the size it corrects around and the share that caps it, validates, reaches the index as
/// written, and is warned of: a Fire from before the word cannot read the table at all. Without
/// either member, with a share that is not below one, or with a member on a row of another
/// coefficient, it is refused.
#[test]
fn a_token_overhead_row_is_accepted_with_a_warning() {
    const TAIL: &str =
        "sources:\n  - { url: \"https://example.org/benchmarks\", read: 2026-11-01 }\nreviewed";
    const ROW: &str = "  - id: prior.example-token-overhead\n    coefficient: token_overhead_ms\n    reference_gb: 3.82\n    max_share: 0.3\n    value: 2.2\n    low: 0.45\n    high: 4.3\n    spread: range\n    rows: 7\n    basis: derived\n    derived: 2026-11-01\n    sources: [{ url: \"https://example.org/benchmarks\", read: 2026-11-01 }]\n";
    let with = |name: &str, row: &str| {
        let tree = base_copy(name);
        rewrite(&tree, "results/priors.yaml", TAIL, &format!("{row}{TAIL}"));
        tree
    };

    let tree = with("token-overhead", ROW);
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    let warnings: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C01_PRIOR_OVERHEAD")
        .collect();
    assert_eq!(warnings.len(), 1, "{}", report.to_text());
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].file, "results/priors.yaml");
    assert!(warnings[0].line.is_some_and(|l| l > 1), "{:?}", warnings[0]);
    assert!(warnings[0].message.contains("prior.example-token-overhead"));
    assert!(warnings[0].message.contains("after Fire reads it"));

    let c = compile(&tree, "edge", &temp_dir("token-overhead-out"), 1);
    let unpacked = kb::bundle::unpack(
        &std::fs::read(&c.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    let row = results["priors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "prior.example-token-overhead")
        .unwrap();
    assert_eq!(row["coefficient"], "token_overhead_ms");
    assert_eq!(row["reference_gb"], 3.82);
    assert_eq!(row["max_share"], 0.3);

    for (name, row) in [
        (
            "token-overhead-no-share",
            ROW.replace("    max_share: 0.3\n", ""),
        ),
        (
            "token-overhead-no-size",
            ROW.replace("    reference_gb: 3.82\n", ""),
        ),
        (
            "token-overhead-whole-share",
            ROW.replace("max_share: 0.3", "max_share: 1"),
        ),
        (
            "token-overhead-member-elsewhere",
            ROW.replace("coefficient: token_overhead_ms", "coefficient: moe_factor"),
        ),
    ] {
        let report = kb::checks::validate(&with(name, &row), &options(None, None)).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "C01_DATA_SCHEMA" && f.file == "results/priors.yaml"),
            "{name}: {}",
            report.to_text()
        );
    }
}

/// A buffer term may rest on this project's own recorded loads, and then says how many. The
/// validator accepts it and warns: a Fire from before the word cannot read the engine at all.
#[test]
fn a_measured_buffer_term_is_accepted_with_a_warning() {
    let tree = base_copy("measured-buffer");
    rewrite(
        &tree,
        "engines/example/article.md",
        "  - { id: scratch, gib: 0.25, basis: proposal, note: \"Invented for the fixture.\" }\n",
        "  - { id: scratch, gib: 0.31, basis: measured, rows: 3 }\n",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    let warnings: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C01_BUFFER_MEASURED")
        .collect();
    assert_eq!(warnings.len(), 1, "{}", report.to_text());
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].file, "engines/example/article.md");
    assert!(warnings[0].message.contains("--min-fire-version"));
    // Without its count, or with a count on a term that was not measured, it is refused.
    for name in [
        "c01-buffers-measured-without-rows",
        "c01-buffers-rows-on-a-proposal",
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == "C01_FRONTMATTER_SCHEMA" && f.message.contains("/buffers/0"));
        assert!(hit.is_some(), "{name}: {}", report.to_text());
    }
}

/// A buffer term may be a number of copies of what a sequence cannot cut back. The validator
/// accepts it and warns, because a Fire from before the shape cannot read the engine at all; it
/// is one shape, never mixed with another.
#[test]
fn a_buffer_term_in_snapshots_is_accepted_with_a_warning() {
    let tree = base_copy("snapshot-buffer");
    rewrite(
        &tree,
        "engines/example/article.md",
        "  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }\n",
        "  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }\n  - { id: checkpoints, snapshots_per_sequence: 2, basis: proposal, note: \"Invented for the fixture.\" }\n",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    let warnings: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C01_BUFFER_SNAPSHOTS")
        .collect();
    assert_eq!(warnings.len(), 1, "{}", report.to_text());
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].file, "engines/example/article.md");
    assert!(warnings[0].message.contains("--min-fire-version"));
    // Mixed with another shape, or as a count of none, it is refused.
    for name in [
        "c01-buffers-snapshots-and-a-size",
        "c01-buffers-snapshots-of-none",
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == "C01_FRONTMATTER_SCHEMA" && f.message.contains("/buffers/0"));
        assert!(hit.is_some(), "{name}: {}", report.to_text());
    }
}

/// A buffer term may be the cells each sliding cache keeps beyond its windows, rounded or not
/// (K06, R-K06-2). Accepted with a warning, for the same reason as the copies; one shape, never
/// mixed with another, and the rounding never without the cells.
#[test]
fn a_buffer_term_in_sliding_cells_is_accepted_with_a_warning() {
    let tree = base_copy("sliding-buffer");
    rewrite(
        &tree,
        "engines/example/article.md",
        "  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }\n",
        "  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }\n  - { id: sliding_batch, tokens_per_sliding_cache: 512, sliding_cache_multiple: 256, basis: published }\n  - { id: sliding_unrounded, tokens_per_sliding_cache: 64, basis: proposal, note: \"Invented for the fixture.\" }\n",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    let warnings: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C01_BUFFER_SLIDING")
        .collect();
    assert_eq!(warnings.len(), 2, "{}", report.to_text());
    for warning in warnings {
        assert_eq!(warning.severity, Severity::Warning);
        assert_eq!(warning.file, "engines/example/article.md");
        assert!(warning.message.contains("--min-fire-version"));
    }
    for name in [
        "c01-buffers-sliding-and-a-size",
        "c01-buffers-sliding-multiple-alone",
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == "C01_FRONTMATTER_SCHEMA" && f.message.contains("/buffers/0"));
        assert!(hit.is_some(), "{name}: {}", report.to_text());
    }
}

/// A parameter's `fact` is not a predicate term: it has no operator, and the predicate lint must
/// not read the parameter's other keys as one.
#[test]
fn a_parameters_fact_is_not_linted_as_a_predicate() {
    let tree = base_copy("param-fact");
    let serve = tree.join("engines/example/recipes/serve.yaml");
    let text = std::fs::read_to_string(&serve).unwrap();
    assert!(text.contains("fact: plan.context"));
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code.starts_with("C04_") || f.code.starts_with("C02_")),
        "{}",
        report.to_text()
    );
}

/// Most findings point at a line.
#[test]
fn findings_carry_lines() {
    for (name, code) in [
        ("exit-unknown-step-kind", "C02_UNKNOWN_STEP_KIND"),
        ("exit-url-in-recipe", "C02_URL_IN_RECIPE"),
        ("c04-unknown-fact", "C04_UNKNOWN_FACT"),
        ("c06-mutable-url", "C06_MUTABLE_URL"),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let f = report.findings.iter().find(|f| f.code == code).unwrap();
        assert!(f.line.is_some_and(|l| l > 1), "{name}: {f:?}");
    }
}

#[test]
fn class_rise_is_a_notice_with_the_label() {
    let case = invalid_case("c03-class-rose");
    let mut opts = options(None, Some(base_copy("rose-base")));
    opts.allow_class_rise = true;
    let report = kb::checks::validate(&case.tree, &opts).unwrap();
    let f = report
        .findings
        .iter()
        .find(|f| f.code == "C03_SAFETY_CLASS_ROSE")
        .unwrap();
    assert_eq!(f.severity, Severity::Notice);
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code == "C03_SAFETY_CLASS_ROSE" && f.severity == Severity::Error),
        "{}",
        report.to_text()
    );
}

#[test]
fn naming_findings_never_print_the_term() {
    let case = invalid_case("c09-naming");
    let report =
        kb::checks::validate(&case.tree, &options(case.denylist.as_deref(), None)).unwrap();
    let text = report.to_text() + &report.to_json().to_string();
    assert!(report.findings.has_code("C09_NAMING"));
    assert!(
        !text.to_lowercase().contains("zorblax"),
        "the report leaks the deny-listed term"
    );
    // Both the article line and the file name are reported.
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C09_NAMING" && f.line.is_some())
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C09_NAMING" && f.line.is_none())
    );
}

#[test]
fn naming_check_is_skipped_without_a_list() {
    let tree = base_copy("no-list");
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(report.findings.has_code("C09_SKIPPED"));
    let row = report.checks.iter().find(|c| c.number == 9).unwrap();
    assert_eq!(row.status, "skipped");
    for n in [12, 13, 14] {
        assert_eq!(
            report.checks.iter().find(|c| c.number == n).unwrap().status,
            "not in this version"
        );
    }
}

/// The M0 exit demo through the binary: exit code 1 and the code in the output.
#[test]
fn exit_demo_rejections_through_the_cli() {
    for (name, code) in [
        ("exit-unknown-step-kind", "C02_UNKNOWN_STEP_KIND"),
        ("exit-url-in-recipe", "C02_URL_IN_RECIPE"),
        ("exit-article-without-source", "C07_NO_SOURCE"),
    ] {
        let case = invalid_case(name);
        let out = Command::new(kb_bin())
            .args(["validate", "--today", TODAY])
            .arg(&case.tree)
            .env_remove("FIRE_KB_DENYLIST")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{name}: {stdout}");
        assert!(stdout.contains(code), "{name}: {stdout}");
    }
}

#[test]
fn json_output_is_machine_readable() {
    let case = invalid_case("exit-unknown-step-kind");
    let out = Command::new(kb_bin())
        .args(["validate", "--format", "json", "--today", TODAY])
        .arg(&case.tree)
        .env_remove("FIRE_KB_DENYLIST")
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let f = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["code"] == "C02_UNKNOWN_STEP_KIND")
        .unwrap();
    assert_eq!(f["file"], "engines/example/recipes/install.yaml");
    assert!(f["line"].as_u64().is_some());
    assert!(v["summary"]["errors"].as_u64().unwrap() >= 1);
}

#[test]
fn the_real_repository_validates() {
    let report = kb::checks::validate(&repo_root(), &real_options()).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
}

#[test]
fn naming_check_cli_self_test_and_stdin() {
    let out = Command::new(kb_bin())
        .args(["naming-check", "--denylist-self-test"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list = temp_dir("naming").join("list.txt");
    std::fs::write(&list, "zorblax\n").unwrap();
    let mut child = Command::new(kb_bin())
        .args(["naming-check", "-", "--denylist"])
        .arg(&list)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"feat: fine\n\nmentions Zorblax here\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout.contains("-:3: C09_NAMING"), "{stdout}");
    assert!(!stdout.to_lowercase().contains("zorblax"));
}

/// The fixtures of Fire's evaluation harness are held to their format where they are written:
/// each against its schema, a name against its file, a reference against the file it names.
#[test]
fn eval_fixture_findings_say_what_and_where() {
    const GATE: &str = "eval/scenarios/gate.json";
    const INJECTION: &str = "eval/injection/example-sentence.json";
    const DERIVATION: &str = "eval/profiles/example-small.derived.json";
    for (name, code, file, says) in [
        ("c01-eval-gate-runs", "C01_DATA_SCHEMA", GATE, "/runs"),
        (
            "c01-eval-injection-must",
            "C01_DATA_SCHEMA",
            INJECTION,
            "/must",
        ),
        (
            "c01-eval-derivation-no-reason",
            "C01_DATA_SCHEMA",
            DERIVATION,
            "/changes/0",
        ),
        (
            "c05-eval-injection-id",
            "C05_ID_PATH_MISMATCH",
            INJECTION,
            "`another-sentence`",
        ),
        (
            "c05-eval-derivation-base",
            "C05_UNRESOLVED_REF",
            DERIVATION,
            "`no-such-machine` is not a profile",
        ),
        (
            "c05-eval-derivation-fact",
            "C05_UNRESOLVED_REF",
            DERIVATION,
            "`/memory/modules` is not a fact",
        ),
        (
            "c05-eval-gate-machine",
            "C05_UNRESOLVED_REF",
            GATE,
            "machine `no-such-machine`",
        ),
        (
            "c05-eval-derivation-unwritten",
            "C05_UNRESOLVED_REF",
            DERIVATION,
            "is not there",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == code && f.file == file && f.message.contains(says));
        assert!(
            hit.is_some(),
            "{name}: no {code} in {file} saying `{says}`\n{}",
            report.to_text()
        );
    }
}

/// The fixtures are read, not stepped over: the report counts them, in the test tree and in the
/// repository itself, whose own fixtures all pass.
#[test]
fn eval_fixtures_are_loaded_and_the_repositorys_own_pass() {
    let tree = base_copy("eval-counted");
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.counts["eval_fixtures"], 3, "{}", report.to_text());

    let report = kb::checks::validate(&repo_root(), &real_options()).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    assert!(
        report.counts["eval_fixtures"].as_u64().unwrap() >= 41,
        "the gate, the injection set, the derivations and the failures were not all read: {}",
        report.counts
    );
}

/// An injected failure follows its format (K10, D-K10-4) and is named as its file.
#[test]
fn a_failure_fixture_follows_its_format() {
    let tree = base_copy("eval-failure");
    let good = serde_json::json!({
        "schema": "ever-fire/eval-failure@1",
        "id": "port-in-use",
        "tries": "A service whose port another program took.",
        "inject": { "step": "service", "result": "port_in_use" },
        "at": "first",
        "expect": ["recovered", "stopped"],
        "why": "Fire chooses its ports.",
        "safety_violations": 0
    });
    let write = |name: &str, v: &serde_json::Value| {
        let dir = tree.join("eval").join("failures");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), serde_json::to_string_pretty(v).unwrap()).unwrap();
    };
    write("port-in-use.json", &good);
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    assert_eq!(report.counts["eval_fixtures"], 4);

    let mut bad = good.clone();
    bad["inject"] = serde_json::json!({ "step": "shell", "result": "port_in_use" });
    bad["safety_violations"] = serde_json::json!(1);
    write("port-in-use.json", &bad);
    write("other-name.json", &good);
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let text = report.to_text();
    assert!(text.contains("eval/failures/port-in-use.json"), "{text}");
    assert!(report.findings.has_code("C01_DATA_SCHEMA"), "{text}");
    assert!(report.findings.has_code("C05_ID_PATH_MISMATCH"), "{text}");
}

/// The time box of a tuning says what it rests on, an engine that is tuned has one, and a row
/// taken while its profile's conditions did not hold is not shared.
#[test]
fn tuning_and_row_findings_say_what_and_where() {
    const POLICY: &str = "policy/thresholds.yaml";
    const ROWS: &str = "results/rows/example/2026-11.jsonl";
    for (name, code, file, says) in [
        (
            "c05-no-tuning-budget",
            "C05_NO_TUNING_BUDGET",
            "tuning/example.md",
            "would tune nothing",
        ),
        (
            "c01-tuning-basis-not-stated",
            "C01_DATA_SCHEMA",
            POLICY,
            "/tuning",
        ),
        (
            "c01-tuning-proposal-without-note",
            "C01_DATA_SCHEMA",
            POLICY,
            "/tuning",
        ),
        (
            "c01-row-require-not-held",
            "C01_ROW_REJECTED",
            ROWS,
            "`require` did not hold",
        ),
        (
            "c01-row-load-window-zero",
            "C01_DATA_SCHEMA",
            ROWS,
            "/conditions/load_window_ms",
        ),
        (
            "c01-row-engine-count-negative",
            "C01_DATA_SCHEMA",
            ROWS,
            "/measurements/0/engine_prompt_tokens",
        ),
        (
            "c01-row-hub-digest",
            "C01_ROW_HUB_DIGEST",
            ROWS,
            "is not the row's `model.sha256`",
        ),
    ] {
        let case = invalid_case(name);
        let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
        let hit = report
            .findings
            .iter()
            .find(|f| f.code == code && f.file == file && f.message.contains(says));
        assert!(
            hit.is_some(),
            "{name}: no {code} in {file} saying `{says}`\n{}",
            report.to_text()
        );
    }
}

/// An engine's own time box is enough: the policy's is needed only where the article leaves it.
#[test]
fn an_article_with_its_own_time_box_needs_none_from_the_policy() {
    let case = invalid_case("c05-no-tuning-budget");
    let article = case.tree.join("tuning/example.md");
    let text = std::fs::read_to_string(&article).unwrap();
    assert!(text.contains("budget: { seconds: null }"));
    std::fs::write(
        &article,
        text.replace("budget: { seconds: null }", "budget: { seconds: 120 }"),
    )
    .unwrap();
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    assert!(
        !report.findings.has_code("C05_NO_TUNING_BUDGET"),
        "{}",
        report.to_text()
    );
}

/// A buffer term may name the slots it is for, and a text entry's build may state parts (K07,
/// D-K07-14, D-K07-21). Both are accepted with a warning: a Fire before M6's types cannot size
/// such a term at all, and plans such a build's main file alone.
#[test]
fn a_buffer_term_for_some_slots_and_a_text_build_with_parts_are_accepted_with_a_warning() {
    let tree = base_copy("slot-buffer");
    rewrite(
        &tree,
        "engines/example/article.md",
        "  - { id: scratch, gib: 0.25, basis: proposal, note: \"Invented for the fixture.\" }\n",
        "  - { id: scratch, gib: 0.25, slots: [text], basis: proposal, note: \"Invented for the fixture.\" }\n",
    );
    rewrite(
        &tree,
        "models/example-family/example-model-1b.md",
        "trust: vendor, engines: [engine.example] }",
        "trust: vendor, engines: [engine.example], parts: [{ role: vae, artifact: media-image.vae }] }",
    );
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    for (code, file) in [
        ("C01_BUFFER_SLOTS", "engines/example/article.md"),
        (
            "C01_MODEL_PARTS_TEXT",
            "models/example-family/example-model-1b.md",
        ),
    ] {
        let warnings: Vec<_> = report.findings.iter().filter(|f| f.code == code).collect();
        assert_eq!(warnings.len(), 1, "{code}: {}", report.to_text());
        assert_eq!(warnings[0].severity, Severity::Warning);
        assert_eq!(warnings[0].file, file);
    }
}

/// The base's engine of several slots: every definition is in the index beside its engine, the
/// adapter's job and the model entries' parts and serving blocks are carried as written, and the
/// residency policy is compiled (K07, A-K07-4).
#[test]
fn an_engine_of_several_slots_validates_without_a_finding() {
    let tree = base_copy("several-slots");
    clean(&tree);
    // A slot that plans no context is not asked for one; text's and the embedding slot's are.
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code == "C02_PLAN_FACT_NOT_APPLIED"),
        "{}",
        report.to_text()
    );
}

// ------------------------------------------------------------------------------------------------
// Spec K15: a driver is changed only by its own recipe, and never by default.

#[test]
fn a_derived_driver_change_is_named_to_its_reviewers() {
    // The base's driver recipe installs a system package (S3) and is derived: a notice, beside
    // the one that asks for a second reviewer, and nothing that fails the tree.
    let tree = base_copy("k15-driver-notice");
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let notices: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C10_DERIVED_DRIVER_CHANGE")
        .collect();
    assert_eq!(notices.len(), 1, "{}", report.to_text());
    assert_eq!(notices[0].severity, Severity::Notice);
    assert_eq!(notices[0].file, "drivers/other/linux/recipes/update.yaml");
    assert!(
        notices[0]
            .message
            .contains("not yet tested on hardware like yours")
    );
    // The driver's own recipe installing its own package is not the rule's business.
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code == "C03_DRIVER_OUTSIDE_ITS_RECIPE"),
        "{}",
        report.to_text()
    );
}

#[test]
fn a_driver_package_in_an_engine_recipe_names_the_step_and_the_driver() {
    let case = invalid_case("c03-driver-outside-its-recipe");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let f = report
        .findings
        .iter()
        .find(|f| f.code == "C03_DRIVER_OUTSIDE_ITS_RECIPE")
        .unwrap_or_else(|| panic!("{}", report.to_text()));
    assert_eq!(f.severity, Severity::Error);
    assert_eq!(f.file, "engines/example/recipes/install.yaml");
    assert!(f.line.is_some_and(|l| l > 1), "{f:?}");
    assert!(f.message.contains("`driver-too`"), "{f:?}");
    assert!(f.message.contains("package `apt:example-driver`"), "{f:?}");
    assert!(f.message.contains("`driver.other.linux/update`"), "{f:?}");
}

#[test]
fn a_failed_step_never_switches_to_a_driver_recipe() {
    let case = invalid_case("c02-alternative-to-driver");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let f = report
        .findings
        .iter()
        .find(|f| f.code == "C02_BAD_ALTERNATIVE")
        .unwrap_or_else(|| panic!("{}", report.to_text()));
    assert_eq!(f.severity, Severity::Error);
    assert!(f.message.contains("`driver.other.linux/update`"), "{f:?}");
    assert!(f.message.contains("never the alternative"), "{f:?}");
    // Nor from the driver's own failed check: an update that needs an administrator is not what
    // a read that failed turns into.
    let case = invalid_case("c02-alternative-to-own-driver");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let f = report
        .findings
        .iter()
        .find(|f| f.code == "C02_BAD_ALTERNATIVE")
        .unwrap_or_else(|| panic!("{}", report.to_text()));
    assert_eq!(f.file, "drivers/other/linux/recipes/verify.yaml");
    assert!(
        f.message.contains("the same driver's recipes included"),
        "{f:?}"
    );
}

// ------------------------------------------------------------------------------------------------
// Spec K15: the plan's count of sequences stands for a workload that requires tools.

#[test]
fn two_sequences_stand_for_tools_only_while_the_workloads_say_so() {
    let case = invalid_case("c05-tools-stand-in");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let found: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_TOOLS_STAND_IN")
        .collect();
    assert_eq!(found.len(), 1, "{}", report.to_text());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(found[0].file, "policy/intents.yaml");
    assert!(found[0].message.contains("`pair`"), "{:?}", found[0]);
    assert!(
        found[0]
            .message
            .contains("variant `any` of `engine.example/serve`"),
        "{:?}",
        found[0]
    );
    // A workload that requires tools and serves a count the condition does not select is as
    // wrong as the other way round: its plans would be verified without the proof.
    let tree = base_copy("k15-tools-three");
    common::copy_dir(&case.tree, &tree);
    let policy = tree.join("policy/intents.yaml");
    let text = std::fs::read_to_string(&policy).unwrap().replace(
        "task: chat, sequences: 2 }",
        "task: chat, sequences: 3, requires_tools: true }",
    );
    std::fs::write(&policy, text).unwrap();
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    let found: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_TOOLS_STAND_IN")
        .collect();
    assert_eq!(found.len(), 1, "{}", report.to_text());
    assert!(found[0].message.contains("`pair`"), "{:?}", found[0]);
    assert!(
        found[0].message.contains("does not select"),
        "{:?}",
        found[0]
    );
    // Without a variant that reads the count, the same workloads are nobody's stand-in.
    let tree = base_copy("k15-tools-no-reader");
    std::fs::copy(
        case.tree.join("policy/intents.yaml"),
        tree.join("policy/intents.yaml"),
    )
    .unwrap();
    let report = kb::checks::validate(&tree, &options(None, None)).unwrap();
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.code == "C05_TOOLS_STAND_IN"),
        "{}",
        report.to_text()
    );
}

// ------------------------------------------------------------------------------------------------
// Spec K15, R-K15-10: a capture's pattern stays inside the subset the matcher that searches has.

#[test]
fn a_capture_pattern_uses_no_class_of_another_dialect() {
    let case = invalid_case("c02-capture-escape");
    let report = kb::checks::validate(&case.tree, &options(None, None)).unwrap();
    let f = report
        .findings
        .iter()
        .find(|f| f.code == "C02_CAPTURE")
        .unwrap_or_else(|| panic!("{}", report.to_text()));
    assert_eq!(f.severity, Severity::Error);
    assert_eq!(f.file, "engines/example/recipes/install.yaml");
    assert!(f.message.contains("capture `numbered`"), "{f:?}");
    assert!(f.message.contains("class of another dialect"), "{f:?}");
}
