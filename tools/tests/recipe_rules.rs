//! The recipe rules Fire's elevated steps need (spec K04, `KR-40` to `KR-52`): what the new shapes
//! accept, how the class table reads them, the review rule of elevation as the exception, and what
//! the compiled index says of an installer and of restarts. Every refusal also has its fixture
//! under `fixtures/invalid/`, run by `every_invalid_fixture_fails_with_its_code`.

mod common;

use std::path::Path;

use common::*;
use kb::checks::Report;
use kb::findings::Severity;
use serde_json::Value;

const DRIVER_RECIPE: &str = "drivers/other/linux/recipes/update.yaml";
const DRIVER_ARTICLE: &str = "drivers/other/linux/article.md";

fn validate(tree: &Path) -> Report {
    kb::checks::validate(tree, &options(None, None)).unwrap()
}

/// Every finding that is not a notice.
fn problems(report: &Report) -> Vec<String> {
    report
        .findings
        .sorted()
        .into_iter()
        .filter(|f| f.severity != Severity::Notice)
        .map(|f| format!("{} {} {:?}: {}", f.code, f.file, f.line, f.message))
        .collect()
}

fn hits<'a>(report: &'a Report, code: &str) -> Vec<&'a kb::findings::Finding> {
    report.findings.iter().filter(|f| f.code == code).collect()
}

fn rewrite(tree: &Path, rel: &str, old: &str, new: &str) {
    let path = tree.join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches(old).count(), 1, "`{old}` in {rel}");
    std::fs::write(&path, text.replace(old, new)).unwrap();
}

fn write(tree: &Path, rel: &str, text: &str) {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The class a recipe's variant computes to.
fn class_of(report: &Report, recipe: &str, variant: &str) -> String {
    let r = report
        .safety
        .iter()
        .find(|r| r.id == recipe)
        .unwrap_or_else(|| panic!("no recipe {recipe}"));
    r.variants
        .iter()
        .find(|v| v.id == variant)
        .unwrap_or_else(|| panic!("no variant {variant} of {recipe}"))
        .class
        .as_str()
        .to_string()
}

/// Step lines of a variant: each flow mapping as one list item, indented under `steps:`.
fn steps(items: &[&str]) -> String {
    items.iter().map(|s| format!("      - {s}\n")).collect()
}

/// The engine's install recipe computes to S2 once it links or keeps something: the base's fix
/// that runs it says so.
fn fix_runs_an_s2_install(tree: &Path) {
    rewrite(
        tree,
        "fixes/example-problem.md",
        "recipe: engine.example/install, safety: S1",
        "recipe: engine.example/install, safety: S2",
    );
}

/// The driver recipe of the base with the given variants: (id, when, priority, step lines).
fn driver_recipe(variants: &[(&str, &str, u8, &str)]) -> String {
    let mut out = String::from(
        "# Synthetic test fixture (not KB content).\n\
         schema: ever-fire/recipe@1\n\
         id: driver.other.linux/update\n\
         subject: driver.other.linux\n\
         verb: update\n\
         summary: Update the example driver to the pinned version.\n\
         variants:\n",
    );
    for (id, when, priority, steps) in variants {
        out.push_str(&format!(
            "  - id: {id}\n    when: {when}\n    priority: {priority}\n    provenance:\n      status: derived\n      derived_from: [{{ url: \"https://example.org/driver/packages\", read: 2026-11-01 }}]\n    steps:\n{steps}    verify:\n      - {{ id: present, kind: probe, facet: gpus, expect: {{ fact: \"gpus[best].driver.version\", ver_gte: \"1.2\" }} }}\n    rollback: auto\n"
        ));
    }
    out
}

const DEBIAN: &str = "{ fact: os.distro, in: [ubuntu, debian] }";
const PKG_STEP: &str = "{ id: install-pkg, kind: pkg, manager: apt, packages: [{ name: example-driver, version: \"1.2.3-1\" }] }";

/// Every new shape, written as the rules allow it, validates with no error and no warning: each
/// setting with its key and value, a boot parameter before a restart, a restart that waits for a
/// sign-in, `why_elevated` on an S3 step, a link, a service's network, a runtime's environment
/// interface (K04, D-K04-1 to D-K04-13).
#[test]
fn the_m4_recipe_vocabulary_validates() {
    let tree = base_copy("m4-vocabulary");
    let lines = steps(&[
        "{ id: install-pkg, kind: pkg, manager: apt, packages: [{ name: example-driver, version: \"1.2.3-1\" }], why_elevated: reason.example-elevated }",
        "{ id: env, kind: os_setting, setting: user_env, key: EXAMPLE_THREADS, value: 8 }",
        "{ id: map-count, kind: os_setting, setting: sysctl, key: vm.max_map_count, value: 262144 }",
        "{ id: dropin, kind: os_setting, setting: systemd_dropin, key: example.service/Service/LimitMEMLOCK, value: infinity }",
        "{ id: modeset, kind: os_setting, setting: kernel_module_option, key: example_drm.modeset, value: true }",
        "{ id: render, kind: os_setting, setting: group_member, key: render }",
        "{ id: plan, kind: os_setting, setting: power_plan, key: performance }",
        "{ id: keep-running, kind: os_setting, setting: linger, key: fire_user }",
        "{ id: gtt, kind: os_setting, setting: boot_param, key: example.gttsize, value: 65536 }",
        "{ id: restart, kind: reboot, reason: reason.example-reboot, until: boot }",
        "{ id: sign-in, kind: reboot, reason: reason.example-reboot, until: sign_in }",
        "{ id: restart-again, kind: reboot, reason: reason.example-reboot }",
    ]);
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[("apt", DEBIAN, 50, &lines)]),
    );
    fix_runs_an_s2_install(&tree);
    rewrite(&tree, DRIVER_ARTICLE, "safety: S3", "safety: S4");
    rewrite(
        &tree,
        "agent/reasons.yaml",
        "reasons:\n",
        "reasons:\n  - { id: reason.example-elevated, text: \"The synthetic driver ships only as a system package.\" }\n",
    );
    // A link from the plan's model into a folder of Fire's.
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "    describe: Folder for this engine build.\n",
        "    describe: Folder for this engine build.\n  model_file: { type: ref, ref: model, from: plan }\n  links_dir: { type: ref, ref: fire_path, default: \"models/links\", from: plan }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-arm64, dest: \"{engine_dir}\" }\n",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-arm64, dest: \"{engine_dir}\" }\n      - { id: link-model, kind: link, source: \"{model_file}\", into: \"{links_dir}\" }\n",
    );
    rewrite(
        &tree,
        "engines/example/service.yaml",
        "network: none }",
        "network: loopback }",
    );
    rewrite(
        &tree,
        "runtimes/example-runtime/article.md",
        "pin: { build: r7, pinned: 2026-11-01 }\n",
        "pin: { build: r7, pinned: 2026-11-01 }\npy_env: { args: [\"sync\", \"--python\", \"{python}\", \"--target\", \"{dest}\", \"--lock\", \"{lock}\", \"--cache\", \"{cache}\"] }\n",
    );
    let report = validate(&tree);
    assert_eq!(problems(&report), Vec::<String>::new());
    assert_eq!(class_of(&report, "driver.other.linux/update", "apt"), "S4");
    // A link reaches a file outside Fire's root: S2.
    assert_eq!(
        class_of(&report, "engine.example/install", "linux-arm64"),
        "S2"
    );
    assert_eq!(
        class_of(&report, "engine.example/install", "linux-x64"),
        "S1"
    );
}

/// The interface's placeholders are whole elements: one joined to text is the schema's to refuse.
#[test]
fn a_py_env_placeholder_is_a_whole_element() {
    let tree = base_copy("py-env-joined");
    rewrite(
        &tree,
        "runtimes/example-runtime/article.md",
        "pin: { build: r7, pinned: 2026-11-01 }\n",
        "pin: { build: r7, pinned: 2026-11-01 }\npy_env: { args: [\"sync\", \"--target={dest}\", \"{lock}\"] }\n",
    );
    let report = validate(&tree);
    assert!(
        hits(&report, "C01_FRONTMATTER_SCHEMA")
            .iter()
            .any(|f| f.file == "runtimes/example-runtime/article.md"),
        "{}",
        report.to_text()
    );
}

/// Where Fire's class table was stricter, the validator's now agrees (K04, D-K04-2): a power
/// plan is S3; the fetch of a container image, through an `enum` parameter too, and a container
/// that is kept are S2.
#[test]
fn the_class_table_agrees_with_fires() {
    let tree = base_copy("class-table");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[(
            "plan",
            DEBIAN,
            50,
            &steps(&["{ id: plan, kind: os_setting, setting: power_plan, key: balanced }"]),
        )]),
    );
    fix_runs_an_s2_install(&tree);
    write(
        &tree,
        "artifacts/images.yaml",
        "# Synthetic test fixture (not KB content): an image pinned by digest.\n\
         - id: example.engine.image\n  kind: container-image\n  image: \"registry.example.org/example/engine@sha256:7777777777777777777777777777777777777777777777777777777777777777\"\n  bytes: 4096\n  sha256: \"7777777777777777777777777777777777777777777777777777777777777777\"\n  licence: MIT\n  restricted: none\n  requires_acceptance: false\n  gated: false\n  supply_chain: image-digest\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "    describe: Folder for this engine build.\n",
        "    describe: Folder for this engine build.\n  image: { type: enum, values: [example.engine.image], from: user, default: example.engine.image }\n",
    );
    rewrite(
        &tree,
        "engines/example/recipes/install.yaml",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-arm64, dest: \"{engine_dir}\" }\n",
        "      - { id: unpack-engine, kind: unpack, artifact: example.engine.linux-arm64, dest: \"{engine_dir}\" }\n      - { id: get-image, kind: fetch, artifact: \"{image}\" }\n      - { id: keep, kind: container, image: \"{image}\", run: { remove: false } }\n",
    );
    let report = validate(&tree);
    assert_eq!(problems(&report), Vec::<String>::new());
    assert_eq!(class_of(&report, "driver.other.linux/update", "plan"), "S3");
    assert_eq!(
        class_of(&report, "engine.example/install", "linux-arm64"),
        "S2"
    );
    assert_eq!(
        class_of(&report, "engine.example/install", "linux-x64"),
        "S1"
    );
}

/// Where a result can be had both ways, the way without an administrator is offered at least at
/// the same priority (K04, D-K04-13): above it, the elevated variant is warned of unless it says
/// why on each of its elevated steps; at the same priority the two are allowed side by side;
/// two variants of one side at one priority are still refused.
#[test]
fn the_unelevated_way_is_offered_first() {
    let user_way = &steps(&[
        "{ id: env, kind: os_setting, setting: user_env, key: EXAMPLE_PATH, value: engines/example }",
    ]);
    let other_user_way = &steps(&[
        "{ id: env, kind: os_setting, setting: user_env, key: EXAMPLE_HOME, value: engines/example }",
    ]);
    let pkg = &steps(&[PKG_STEP]);
    let tree = base_copy("elevated-above");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[("system", DEBIAN, 60, pkg), ("user", DEBIAN, 50, user_way)]),
    );
    let report = validate(&tree);
    let warned = hits(&report, "C03_ELEVATED_PREFERRED");
    assert_eq!(warned.len(), 1, "{}", report.to_text());
    assert_eq!(warned[0].severity, Severity::Warning);
    assert_eq!(warned[0].file, DRIVER_RECIPE);
    assert!(
        warned[0].message.contains("`system`") && warned[0].message.contains("`user`"),
        "{}",
        warned[0].message
    );

    // Saying why on the elevated step answers the review.
    rewrite(
        &tree,
        "agent/reasons.yaml",
        "reasons:\n",
        "reasons:\n  - { id: reason.example-elevated, text: \"The user's own way leaves the driver as it is.\" }\n",
    );
    rewrite(
        &tree,
        DRIVER_RECIPE,
        "version: \"1.2.3-1\" }] }",
        "version: \"1.2.3-1\" }], why_elevated: reason.example-elevated }",
    );
    assert_eq!(problems(&validate(&tree)), Vec::<String>::new());

    // At the same priority the two stand side by side, and Fire takes the one that needs none.
    let tree = base_copy("elevated-beside");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[("system", DEBIAN, 50, pkg), ("user", DEBIAN, 50, user_way)]),
    );
    assert_eq!(problems(&validate(&tree)), Vec::<String>::new());

    // Below it: nothing to say.
    let tree = base_copy("elevated-below");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[("system", DEBIAN, 40, pkg), ("user", DEBIAN, 50, user_way)]),
    );
    assert_eq!(problems(&validate(&tree)), Vec::<String>::new());

    // Two ways without an administrator at one priority are still two answers to one question.
    let tree = base_copy("unelevated-twice");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[
            ("system", DEBIAN, 60, pkg),
            ("user", DEBIAN, 50, user_way),
            ("other", DEBIAN, 50, other_user_way),
        ]),
    );
    let report = validate(&tree);
    assert_eq!(
        hits(&report, "C02_VARIANT_OVERLAP").len(),
        1,
        "{}",
        report.to_text()
    );
}

/// A switch names another variant of the recipe, or another recipe: both wrong forms are found.
#[test]
fn a_switch_names_another_variant_or_recipe() {
    let case = invalid_case("c02-switch-variant");
    let report = validate(&case.tree);
    let found = hits(&report, "C02_BAD_ALTERNATIVE");
    assert_eq!(found.len(), 2, "{}", report.to_text());
    assert!(found.iter().all(|f| f.file == DRIVER_RECIPE));
}

/// `why_elevated` is refused on the probe, not on the package step beside it, which is S3.
#[test]
fn why_elevated_is_refused_only_below_s3() {
    let case = invalid_case("c02-why-elevated");
    let report = validate(&case.tree);
    let found = hits(&report, "C02_WHY_ELEVATED");
    assert_eq!(found.len(), 1, "{}", report.to_text());
    assert!(
        found[0].message.contains("`present`"),
        "{}",
        found[0].message
    );
    // The reason the pkg step names resolves; one that does not is reported.
    assert!(!report.findings.has_code("C05_UNRESOLVED_REF"));
    let tree = base_copy("why-elevated-unknown");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[(
            "apt",
            DEBIAN,
            50,
            "      - { id: install-pkg, kind: pkg, manager: apt, packages: [{ name: example-driver, version: \"1.2.3-1\" }], why_elevated: reason.not-written }\n",
        )]),
    );
    let report = validate(&tree);
    assert!(
        hits(&report, "C05_UNRESOLVED_REF")
            .iter()
            .any(|f| f.message.contains("reason.not-written")),
        "{}",
        report.to_text()
    );
}

/// A `kernel_module_option` needs no restart after it (a later step may load the module), and a
/// `boot_param` in a rollback is held to the same rule as one in the steps.
#[test]
fn only_a_boot_parameter_needs_a_restart_after_it() {
    let tree = base_copy("module-option");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[(
            "apt",
            DEBIAN,
            50,
            "      - { id: modeset, kind: os_setting, setting: kernel_module_option, key: example_drm.modeset, value: true }\n",
        )]),
    );
    assert_eq!(problems(&validate(&tree)), Vec::<String>::new());

    let tree = base_copy("boot-param-rollback");
    write(
        &tree,
        DRIVER_RECIPE,
        &driver_recipe(&[(
            "apt",
            DEBIAN,
            50,
            "      - { id: gtt, kind: os_setting, setting: boot_param, key: example.gttsize, value: 65536 }\n      - { id: restart, kind: reboot, reason: reason.example-reboot }\n",
        )])
        .replace(
            "    rollback: auto\n",
            "    rollback:\n      - { id: undo-gtt, kind: os_setting, setting: boot_param, key: example.gttsize, value: 4096 }\n",
        ),
    );
    rewrite(&tree, DRIVER_ARTICLE, "safety: S3", "safety: S4");
    let report = validate(&tree);
    let found = hits(&report, "C02_BOOT_PARAM_NO_REBOOT");
    assert_eq!(found.len(), 1, "{}", report.to_text());
    assert!(
        found[0].message.contains("`undo-gtt`"),
        "{}",
        found[0].message
    );
}

// ── the compiled index ──────────────────────────────────────────────────────────────────────

const INSTALLER_PINS: &str = "# Synthetic test fixture (not KB content): installers on the reserved example.org domain.\n\
- id: example.driver.exe\n  kind: driver-installer\n  urls: [\"https://example.org/releases/download/d1/example-driver.exe\"]\n  bytes: 2048\n  sha256: \"8888888888888888888888888888888888888888888888888888888888888888\"\n  licence: MIT\n  restricted: none\n  requires_acceptance: false\n  gated: false\n  supply_chain: hashed-archive\n  format: exe\n\
- id: example.driver.deb\n  kind: driver-installer\n  urls: [\"https://example.org/releases/download/d1/example-driver.deb\"]\n  bytes: 2048\n  sha256: \"9999999999999999999999999999999999999999999999999999999999999999\"\n  licence: MIT\n  restricted: none\n  requires_acceptance: false\n  gated: false\n  supply_chain: hashed-archive\n  format: deb\n";

/// A tree whose driver installs through three installer variants: an `exe` that may ask for a
/// restart, with no rollback steps; a `deb`; an `exe` whose variant declares rollback steps.
fn installer_tree(name: &str) -> std::path::PathBuf {
    let tree = base_copy(name);
    write(&tree, "artifacts/installers.yaml", INSTALLER_PINS);
    let exe = steps(&[
        "{ id: get, kind: fetch, artifact: example.driver.exe }",
        "{ id: run-installer, kind: installer, artifact: example.driver.exe, args: [\"--quiet\"], exit_codes: { ok: [0], reboot_required: [3010] } }",
        "{ id: render, kind: os_setting, setting: group_member, key: render }",
        "{ id: restart, kind: reboot, reason: reason.example-reboot }",
    ]);
    let deb = steps(&[
        "{ id: get, kind: fetch, artifact: example.driver.deb }",
        "{ id: run-installer, kind: installer, artifact: example.driver.deb, exit_codes: { ok: [0] } }",
    ]);
    let declared = steps(&[
        "{ id: get, kind: fetch, artifact: example.driver.exe }",
        "{ id: run-installer, kind: installer, artifact: example.driver.exe, exit_codes: { ok: [0] } }",
    ]);
    let recipe = driver_recipe(&[
        ("exe", DEBIAN, 50, &exe),
        ("deb", DEBIAN, 40, &deb),
        ("declared", DEBIAN, 30, &declared),
    ]);
    // The third variant's own rollback: the installer's uninstall mode.
    let (head, tail) = recipe.rsplit_once("    rollback: auto\n").unwrap();
    let recipe = format!(
        "{head}    rollback:\n      - {{ id: remove, kind: installer, artifact: example.driver.exe, args: [\"--uninstall\"], exit_codes: {{ ok: [0] }} }}\n{tail}"
    );
    write(&tree, DRIVER_RECIPE, &recipe);
    rewrite(&tree, DRIVER_ARTICLE, "safety: S3", "safety: S4");
    tree
}

/// The recipe index of a compiled tree, by recipe id.
fn compiled_recipe(tree: &Path, id: &str) -> Value {
    let out = temp_dir("recipe-rules-out");
    let c = compile(tree, "edge", &out, 1);
    let archive = std::fs::read(&c.bundle_path).unwrap();
    let unpacked = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let recipes: Value = serde_json::from_slice(&unpacked["index/recipes.json"]).unwrap();
    recipes["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["recipe"]["id"] == id)
        .unwrap()
        .clone()
}

/// The index marks an installer nothing can undo, and counts what can make a run wait for a
/// restart (K04, D-K04-8). The source is not changed.
#[test]
fn installer_marks_and_restart_counts_reach_the_index() {
    let tree = installer_tree("installer-index");
    let entry = compiled_recipe(&tree, "driver.other.linux/update");
    let installer = |variant: usize| &entry["recipe"]["variants"][variant]["steps"][1];
    assert_eq!(installer(0)["kind"], "installer");
    assert_eq!(installer(0)["irreversible"], true, "{entry}");
    // A package file is undone as a package; declared rollback steps undo it.
    assert!(installer(1).get("irreversible").is_none(), "{entry}");
    assert!(installer(2).get("irreversible").is_none(), "{entry}");
    // The rollback's own installer is not marked: a rollback step has no undo of its own.
    assert!(
        entry["recipe"]["variants"][2]["rollback"][0]
            .get("irreversible")
            .is_none()
    );
    let reboots: Vec<u64> = entry["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["reboots"].as_u64().unwrap())
        .collect();
    // The installer that may ask, the group, the restart; none; none.
    assert_eq!(reboots, [3, 0, 0]);
    let source = std::fs::read_to_string(tree.join(DRIVER_RECIPE)).unwrap();
    assert!(!source.contains("irreversible"));

    // With an uninstall recipe beside it, the subject can be undone, and nothing is marked.
    let tree = installer_tree("installer-index-uninstall");
    rewrite(
        &tree,
        DRIVER_ARTICLE,
        "recipes: [update]",
        "recipes: [update, uninstall]",
    );
    write(
        &tree,
        "drivers/other/linux/recipes/uninstall.yaml",
        "# Synthetic test fixture (not KB content).\n\
         schema: ever-fire/recipe@1\n\
         id: driver.other.linux/uninstall\n\
         subject: driver.other.linux\n\
         verb: uninstall\n\
         summary: Remove the example driver.\n\
         variants:\n\
         \x20 - id: exe\n\
         \x20   when: { fact: os.distro, in: [ubuntu, debian] }\n\
         \x20   priority: 50\n\
         \x20   provenance:\n\
         \x20     status: derived\n\
         \x20     derived_from: [{ url: \"https://example.org/driver/packages\", read: 2026-11-01 }]\n\
         \x20   steps:\n\
         \x20     - { id: remove, kind: installer, artifact: example.driver.exe, args: [\"--uninstall\"], exit_codes: { ok: [0] } }\n\
         \x20   rollback: auto\n",
    );
    let entry = compiled_recipe(&tree, "driver.other.linux/update");
    assert!(
        entry["recipe"]["variants"][0]["steps"][1]
            .get("irreversible")
            .is_none(),
        "{entry}"
    );
}

/// A recipe that already says `irreversible: true` on such an installer keeps it, and its note.
#[test]
fn an_installer_the_author_marks_stays_marked() {
    let tree = installer_tree("installer-marked");
    rewrite(
        &tree,
        DRIVER_RECIPE,
        "exit_codes: { ok: [0], reboot_required: [3010] } }",
        "exit_codes: { ok: [0], reboot_required: [3010] }, irreversible: true, note: \"A machine-wide runtime other programs share.\" }",
    );
    let entry = compiled_recipe(&tree, "driver.other.linux/update");
    let step = &entry["recipe"]["variants"][0]["steps"][1];
    assert_eq!(step["irreversible"], true);
    assert_eq!(step["note"], "A machine-wide runtime other programs share.");
}
