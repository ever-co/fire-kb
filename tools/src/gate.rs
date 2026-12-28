//! `kb gate`: the release gates of spec K10.
//!
//! - **The verification gate** (D-K10-5 … D-K10-9): for every cell of the test
//!   matrix in `gates/release.yaml`, which recipe variants can run there, which engine is the
//!   default for each slot, and whether a recorded run proves the default path. Predicates are
//!   evaluated in three values over the facts a cell states: a fact a cell does not state is
//!   unknown, and a variant whose predicate turns on it is one that can run there.
//! - **The coverage table** (D-K10-10): cell × slot × subject × verb → verified, failing, derived.
//! - **The brain evaluation gate** (design §8 check 13, D-K10-11): each brain the gate file names
//!   has a record of Fire's harness, made over the inputs of this release, that meets the
//!   thresholds of `eval/scenarios/gate.json`.
//!
//! The report blocks nothing by itself; `kb gate --require` exits 1 when a gate is not met.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path as FsPath;

use serde_json::{Value, json};

use crate::checks::version_cmp;
use crate::findings::Findings;
use crate::index::Index;
use crate::repo::{self, Article, Kb, Recipe};
use crate::safety::{self, Class};
use crate::schemas;

/// The gate file, relative to the repository root.
pub const GATE_FILE: &str = "gates/release.yaml";
/// The schema of a brain's record.
pub const BRAIN_EVAL_SCHEMA: &str = "brain-eval.schema.json";
/// Every slot, in the vocabulary's order.
const SLOTS: [&str; 8] = [
    "text",
    "embeddings",
    "rerank",
    "stt",
    "tts",
    "image",
    "video",
    "realtime",
];

// ------------------------------------------------------------------------------------------------
// Three-valued predicates

/// The value of a predicate on a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    True,
    False,
    Unknown,
}

impl Tri {
    fn from_bool(b: bool) -> Tri {
        if b { Tri::True } else { Tri::False }
    }
    fn not(self) -> Tri {
        match self {
            Tri::True => Tri::False,
            Tri::False => Tri::True,
            Tri::Unknown => Tri::Unknown,
        }
    }
}

/// What a cell states about one fact.
#[derive(Debug, Clone, PartialEq)]
pub enum Domain {
    /// The fact's value on every machine of the cell.
    Known(Value),
    /// One of these, not known which.
    OneOf(Vec<Value>),
    /// None of these.
    NotIn(Vec<Value>),
}

impl Domain {
    /// Read a cell's fact as `gates/release.yaml` writes it.
    pub fn parse(v: &Value) -> Domain {
        if let Some(list) = v.get("one_of").and_then(Value::as_array) {
            return Domain::OneOf(list.clone());
        }
        if let Some(list) = v.get("not_in").and_then(Value::as_array) {
            return Domain::NotIn(list.clone());
        }
        Domain::Known(v.clone())
    }
}

/// The facts a predicate is evaluated over: a cell's, and the slot being planned.
pub struct Facts<'a> {
    pub cell: &'a BTreeMap<String, Domain>,
    pub slot: Option<&'a str>,
}

impl Facts<'_> {
    fn get(&self, fact: &str) -> Option<Domain> {
        if fact == "plan.slot" {
            return self.slot.map(|s| Domain::Known(Value::from(s)));
        }
        self.cell.get(fact).cloned()
    }
}

/// Evaluate a predicate (design §3.3) in three values.
pub fn eval(pred: &Value, facts: &Facts) -> Tri {
    if let Some(terms) = pred.get("all").and_then(Value::as_array) {
        let mut out = Tri::True;
        for t in terms {
            match eval(t, facts) {
                Tri::False => return Tri::False,
                Tri::Unknown => out = Tri::Unknown,
                Tri::True => {}
            }
        }
        return out;
    }
    if let Some(terms) = pred.get("any").and_then(Value::as_array) {
        let mut out = Tri::False;
        for t in terms {
            match eval(t, facts) {
                Tri::True => return Tri::True,
                Tri::Unknown => out = Tri::Unknown,
                Tri::False => {}
            }
        }
        return out;
    }
    if let Some(inner) = pred.get("not") {
        return eval(inner, facts).not();
    }
    let Some(fact) = pred.get("fact").and_then(Value::as_str) else {
        return Tri::Unknown;
    };
    let Some((op, operand)) = pred
        .as_object()
        .and_then(|o| o.iter().find(|(k, _)| k.as_str() != "fact"))
    else {
        return Tri::Unknown;
    };
    // A comparison with a computed value (`artifacts_total`) depends on the plan.
    if operand.is_object() {
        return Tri::Unknown;
    }
    let Some(domain) = facts.get(fact) else {
        return Tri::Unknown;
    };
    match domain {
        Domain::Known(v) => apply(&v, op, operand).map_or(Tri::Unknown, Tri::from_bool),
        Domain::OneOf(values) => {
            let results: Vec<Option<bool>> = values.iter().map(|v| apply(v, op, operand)).collect();
            if results.iter().all(|r| *r == Some(true)) {
                Tri::True
            } else if results.iter().all(|r| *r == Some(false)) {
                Tri::False
            } else {
                Tri::Unknown
            }
        }
        Domain::NotIn(excluded) => {
            let out = |x: &Value| excluded.iter().any(|e| same(e, x));
            match op.as_str() {
                "eq" if out(operand) => Tri::False,
                "ne" if out(operand) => Tri::True,
                "in" if operand
                    .as_array()
                    .is_some_and(|list| !list.is_empty() && list.iter().all(out)) =>
                {
                    Tri::False
                }
                "exists" => Tri::from_bool(operand.as_bool() == Some(true)),
                _ => Tri::Unknown,
            }
        }
    }
}

/// Two JSON values as a predicate compares them: numbers by value, the rest exactly.
fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// One operator on a known value; `None` where it does not apply to the value's type.
fn apply(v: &Value, op: &str, operand: &Value) -> Option<bool> {
    let number = |x: &Value| x.as_f64();
    Some(match op {
        "eq" => same(v, operand),
        "ne" => !same(v, operand),
        "in" => operand.as_array()?.iter().any(|x| same(v, x)),
        "has" => v.as_array()?.iter().any(|x| same(x, operand)),
        "has_any" => {
            let have = v.as_array()?;
            operand
                .as_array()?
                .iter()
                .any(|x| have.iter().any(|h| same(h, x)))
        }
        "has_all" => {
            let have = v.as_array()?;
            operand
                .as_array()?
                .iter()
                .all(|x| have.iter().any(|h| same(h, x)))
        }
        "gt" => number(v)? > number(operand)?,
        "gte" => number(v)? >= number(operand)?,
        "lt" => number(v)? < number(operand)?,
        "lte" => number(v)? <= number(operand)?,
        "ver_gte" => version_cmp(v.as_str()?, operand.as_str()?).is_ge(),
        "ver_lt" => version_cmp(v.as_str()?, operand.as_str()?).is_lt(),
        "exists" => operand.as_bool()?,
        "matches" => {
            // The pattern carries its own anchors, as Fire reads it (`^nvidia\.`).
            let re = regex::Regex::new(operand.as_str()?).ok()?;
            re.is_match(v.as_str()?)
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------------------------------------
// The gate file

/// One cell of the test matrix.
#[derive(Debug, Clone)]
pub struct Cell {
    pub id: String,
    pub matrix: u64,
    pub machine: String,
    pub who: String,
    pub families: Vec<String>,
    pub facts: BTreeMap<String, Domain>,
}

/// One model type of rule 2.
#[derive(Debug, Clone)]
pub struct ModelType {
    pub name: String,
    pub slots: Vec<String>,
    pub families: Vec<String>,
}

/// `gates/release.yaml`, read.
#[derive(Debug, Clone)]
pub struct GateFile {
    pub intent: String,
    pub path_verbs: Vec<String>,
    pub elevated: Class,
    pub families: Vec<String>,
    pub text: String,
    pub model_types: Vec<ModelType>,
    pub brains: Vec<String>,
    pub cells: Vec<Cell>,
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

impl GateFile {
    /// Read the gate file's value. It is checked against its schema by `kb validate`; here a
    /// missing member is an empty one.
    pub fn from_value(v: &Value) -> GateFile {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let cells = v
            .get("cells")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|c| Cell {
                id: c.get("id").and_then(Value::as_str).unwrap_or("").into(),
                matrix: c.get("matrix").and_then(Value::as_u64).unwrap_or(0),
                machine: c
                    .get("machine")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
                who: c.get("who").and_then(Value::as_str).unwrap_or("").into(),
                families: strings(c.get("families")),
                facts: c
                    .get("facts")
                    .and_then(Value::as_object)
                    .map(|o| {
                        o.iter()
                            .map(|(k, v)| (k.clone(), Domain::parse(v)))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect();
        let model_types = v
            .get("model_types")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|m| ModelType {
                name: m.get("type").and_then(Value::as_str).unwrap_or("").into(),
                slots: strings(m.get("slots")),
                families: strings(m.get("families")),
            })
            .collect();
        GateFile {
            intent: s("intent"),
            path_verbs: strings(v.get("path_verbs")),
            elevated: Class::parse(&s("elevated")).unwrap_or(Class(3)),
            families: strings(v.get("families")),
            text: if s("text").is_empty() {
                "text".into()
            } else {
                s("text")
            },
            model_types,
            brains: strings(v.get("brains")),
            cells,
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Variants, engines and evidence

/// What the gate knows about one variant.
#[derive(Debug, Clone)]
pub struct VariantInfo {
    pub recipe: String,
    pub id: String,
    pub class: Class,
    /// `verified` or `derived`, as its provenance says.
    pub status: String,
}

/// A variant as it stands on one cell.
#[derive(Debug, Clone)]
pub struct OnCell {
    pub info: VariantInfo,
    pub verified_here: bool,
    pub failing_here: bool,
}

impl OnCell {
    fn status(&self) -> &'static str {
        if self.verified_here {
            "verified"
        } else if self.failing_here {
            "failing"
        } else {
            "derived"
        }
    }
}

struct World<'a> {
    kb: &'a Kb,
    ix: &'a Index<'a>,
    gate: &'a GateFile,
    classes: BTreeMap<(String, String), Class>,
}

fn family_of(class: &str) -> &str {
    class.split('.').next().unwrap_or(class)
}

/// Whether an `os` string of a run or a `verified_on` entry ("windows 11") fits the cell.
fn os_fits(os: &str, cell: &Cell) -> bool {
    let family = Value::from(os.split(' ').next().unwrap_or(os));
    match cell.facts.get("os.family") {
        None => true,
        Some(Domain::Known(v)) => same(v, &family),
        Some(Domain::OneOf(list)) => list.iter().any(|v| same(v, &family)),
        Some(Domain::NotIn(list)) => !list.iter().any(|v| same(v, &family)),
    }
}

fn evidence_fits(class: &str, os: &str, cell: &Cell) -> bool {
    cell.families.iter().any(|f| f == family_of(class)) && os_fits(os, cell)
}

impl<'a> World<'a> {
    fn new(kb: &'a Kb, ix: &'a Index<'a>, gate: &'a GateFile) -> World<'a> {
        let mut classes = BTreeMap::new();
        for r in &kb.recipes {
            let s = safety::recipe_safety(r, ix);
            for v in s.variants {
                classes.insert((r.id().to_string(), v.id), v.class);
            }
        }
        World {
            kb,
            ix,
            gate,
            classes,
        }
    }

    /// The variants of a recipe that can be selected on a cell for a slot: those whose
    /// predicates are not false there, in priority order, down to the first whose `when` holds.
    fn selectable(&self, r: &Recipe, cell: &Cell, slot: Option<&str>) -> Vec<OnCell> {
        let facts = Facts {
            cell: &cell.facts,
            slot,
        };
        let doc = &r.doc.value;
        let any_is = |key: &str, t: Tri| {
            doc.get(key)
                .and_then(Value::as_array)
                .is_some_and(|ps| ps.iter().any(|p| eval(p, &facts) == t))
        };
        if any_is("requires", Tri::False) || any_is("conflicts", Tri::True) {
            return Vec::new();
        }
        let mut variants: Vec<&Value> = doc
            .get("variants")
            .and_then(Value::as_array)
            .map(|a| a.iter().collect())
            .unwrap_or_default();
        variants.sort_by_key(|v| std::cmp::Reverse(v.get("priority").and_then(Value::as_i64)));
        let mut out = Vec::new();
        for v in variants {
            let w = v.get("when").map_or(Tri::True, |p| eval(p, &facts));
            if w == Tri::False {
                continue;
            }
            out.push(self.on_cell(r, v, cell));
            if w == Tri::True {
                break;
            }
        }
        out
    }

    fn on_cell(&self, r: &Recipe, v: &Value, cell: &Cell) -> OnCell {
        let id = v
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let status = v
            .pointer("/provenance/status")
            .and_then(Value::as_str)
            .unwrap_or("derived")
            .to_string();
        let verified_here = status == "verified"
            && v.pointer("/provenance/verified_on")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .any(|e| {
                    let s = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("");
                    evidence_fits(s("class"), s("os"), cell)
                });
        let failing_here = self.kb.runs.iter().any(|run| {
            let s = |k: &str| run.value.get(k).and_then(Value::as_str).unwrap_or("");
            s("recipe") == r.id()
                && s("variant") == id
                && s("outcome") == "failed"
                && evidence_fits(s("class"), s("os"), cell)
        });
        OnCell {
            info: VariantInfo {
                recipe: r.id().to_string(),
                class: self
                    .classes
                    .get(&(r.id().to_string(), id.clone()))
                    .copied()
                    .unwrap_or(Class(0)),
                id,
                status,
            },
            verified_here,
            failing_here,
        }
    }

    /// Engine articles Fire offers (`active` or `experimental`) that list the slot and apply to
    /// the cell.
    fn engines_for(&self, cell: &Cell, slot: &str) -> Vec<&'a Article> {
        let facts = Facts {
            cell: &cell.facts,
            slot: Some(slot),
        };
        self.kb
            .articles
            .iter()
            .filter(|a| a.ty() == "engine")
            .filter(|a| {
                matches!(
                    a.meta.value.get("status").and_then(Value::as_str),
                    None | Some("active" | "experimental")
                )
            })
            .filter(|a| strings(a.meta.value.get("slots")).iter().any(|s| s == slot))
            .filter(|a| {
                a.meta
                    .value
                    .get("applies_to")
                    .is_none_or(|p| eval(p, &facts) != Tri::False)
            })
            .collect()
    }

    /// The engine's priority for the gate's intent on a cell: its first entry whose `when` is not
    /// false.
    fn priority(&self, a: &Article, cell: &Cell, slot: &str) -> Option<i64> {
        let facts = Facts {
            cell: &cell.facts,
            slot: Some(slot),
        };
        a.meta
            .value
            .get("priority")
            .and_then(Value::as_array)?
            .iter()
            .find(|p| p.get("when").is_none_or(|w| eval(w, &facts) != Tri::False))?
            .pointer(&format!("/intents/{}", self.gate.intent))
            .and_then(Value::as_i64)
    }

    /// The default engine of a slot on a cell (D-K10-7).
    fn default_engine(&self, cell: &Cell, slot: &str) -> Option<&'a Article> {
        let mut best: Option<(i64, &'a Article)> = None;
        for a in self.engines_for(cell, slot) {
            let Some(p) = self.priority(a, cell, slot) else {
                continue;
            };
            if best.is_none_or(|(bp, ba)| p > bp || (p == bp && a.id() < ba.id())) {
                best = Some((p, a));
            }
        }
        best.map(|(_, a)| a)
    }

    fn recipe(&self, subject: &str, verb: &str) -> Option<&'a Recipe> {
        self.ix.recipes.get(&format!("{subject}/{verb}")).copied()
    }

    /// The default path of a slot on a cell.
    fn path(&self, cell: &Cell, slot: &str) -> Path {
        let Some(engine) = self.default_engine(cell, slot) else {
            return Path {
                engine: None,
                steps: Vec::new(),
            };
        };
        let declared = strings(engine.meta.value.get("recipes"));
        let steps = self
            .gate
            .path_verbs
            .iter()
            .filter(|verb| declared.contains(verb))
            .filter_map(|verb| {
                let r = self.recipe(engine.id(), verb)?;
                Some(Step {
                    verb: verb.clone(),
                    variants: self.selectable(r, cell, Some(slot)),
                })
            })
            .collect();
        Path {
            engine: Some(engine.id().to_string()),
            steps,
        }
    }
}

/// One verb of a default path on a cell.
#[derive(Debug, Clone)]
pub struct Step {
    pub verb: String,
    pub variants: Vec<OnCell>,
}

impl Step {
    pub fn verified(&self) -> bool {
        self.variants.iter().any(|v| v.verified_here)
    }
}

/// The default path of a slot on a cell.
#[derive(Debug, Clone)]
pub struct Path {
    pub engine: Option<String>,
    pub steps: Vec<Step>,
}

impl Path {
    /// Every verb has a selectable variant verified on the cell.
    pub fn verified(&self) -> bool {
        self.engine.is_some() && !self.steps.is_empty() && self.steps.iter().all(Step::verified)
    }

    /// Why the path is not verified, in a few words.
    pub fn gap(&self) -> String {
        let Some(engine) = &self.engine else {
            return "no engine offers this slot here".into();
        };
        if self.steps.is_empty() {
            return format!("{engine} declares none of the path's verbs");
        }
        let mut parts = Vec::new();
        for s in &self.steps {
            if s.variants.is_empty() {
                parts.push(format!("{}: no variant for this cell", s.verb));
            } else if !s.verified() {
                let statuses: BTreeSet<&str> = s.variants.iter().map(OnCell::status).collect();
                parts.push(format!(
                    "{} ({})",
                    s.verb,
                    statuses.into_iter().collect::<Vec<_>>().join("/")
                ));
            }
        }
        format!("{engine}: {}", parts.join(", "))
    }

    fn to_json(&self) -> Value {
        json!({
            "engine": self.engine,
            "verified": self.verified(),
            "steps": self.steps.iter().map(|s| json!({
                "verb": s.verb,
                "verified": s.verified(),
                "variants": s.variants.iter().map(|v| json!({
                    "id": v.info.id,
                    "class": v.info.class.as_str(),
                    "status": v.status(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
    }
}

// ------------------------------------------------------------------------------------------------
// The verification gate

/// Whether one family (or one slot on one family) has its default path verified somewhere.
#[derive(Debug, Clone)]
pub struct FamilyResult {
    pub slot: String,
    pub family: String,
    /// The model type of rule 2; `None` for rule 1.
    pub model_type: Option<String>,
    /// (cell, its default path) for every cell of the family.
    pub cells: Vec<(Cell, Path)>,
}

impl FamilyResult {
    pub fn met(&self) -> bool {
        self.cells.iter().any(|(_, p)| p.verified())
    }
}

/// A variant of rule 3: elevated, selectable on a default path, and where.
#[derive(Debug, Clone)]
pub struct Elevated {
    pub info: VariantInfo,
    pub cells: BTreeSet<String>,
    pub slots: BTreeSet<String>,
}

impl Elevated {
    pub fn met(&self) -> bool {
        self.info.status == "verified"
    }
}

#[derive(Debug, Clone)]
pub struct Verification {
    pub text: Vec<FamilyResult>,
    pub model_types: Vec<FamilyResult>,
    pub elevated: Vec<Elevated>,
}

impl Verification {
    pub fn missing(&self) -> usize {
        self.text.iter().filter(|f| !f.met()).count()
            + self.model_types.iter().filter(|f| !f.met()).count()
            + self.elevated.iter().filter(|e| !e.met()).count()
    }
    pub fn met(&self) -> bool {
        self.missing() == 0
    }
}

fn family_result(
    w: &World,
    slot: &str,
    family: &str,
    model_type: Option<&str>,
    paths: &BTreeMap<(String, String), Path>,
) -> FamilyResult {
    let cells = w
        .gate
        .cells
        .iter()
        .filter(|c| c.families.iter().any(|f| f == family))
        .map(|c| {
            // A cell of several families proves each with evidence of that family alone.
            if c.families.len() == 1 {
                let p = paths
                    .get(&(c.id.clone(), slot.to_string()))
                    .cloned()
                    .unwrap_or_else(|| w.path(c, slot));
                (c.clone(), p)
            } else {
                let mut only = c.clone();
                only.families = vec![family.to_string()];
                let p = w.path(&only, slot);
                (c.clone(), p)
            }
        })
        .collect();
    FamilyResult {
        slot: slot.into(),
        family: family.into(),
        model_type: model_type.map(str::to_string),
        cells,
    }
}

fn verification(w: &World) -> Verification {
    // Every slot the gate asks about, on every cell: the default paths, computed once.
    let mut slots: Vec<String> = vec![w.gate.text.clone()];
    for m in &w.gate.model_types {
        for s in &m.slots {
            if !slots.contains(s) {
                slots.push(s.clone());
            }
        }
    }
    let mut paths: BTreeMap<(String, String), Path> = BTreeMap::new();
    for c in &w.gate.cells {
        for s in &slots {
            paths.insert((c.id.clone(), s.clone()), w.path(c, s));
        }
    }
    let text = w
        .gate
        .families
        .iter()
        .map(|f| family_result(w, &w.gate.text, f, None, &paths))
        .collect();
    let mut model_types = Vec::new();
    for m in &w.gate.model_types {
        for s in &m.slots {
            for f in &m.families {
                model_types.push(family_result(w, s, f, Some(&m.name), &paths));
            }
        }
    }
    let mut elevated: BTreeMap<(String, String), Elevated> = BTreeMap::new();
    for ((cell, slot), p) in &paths {
        for step in &p.steps {
            for v in &step.variants {
                if v.info.class < w.gate.elevated {
                    continue;
                }
                let e = elevated
                    .entry((v.info.recipe.clone(), v.info.id.clone()))
                    .or_insert_with(|| Elevated {
                        info: v.info.clone(),
                        cells: BTreeSet::new(),
                        slots: BTreeSet::new(),
                    });
                e.cells.insert(cell.clone());
                e.slots.insert(slot.clone());
            }
        }
    }
    Verification {
        text,
        model_types,
        elevated: elevated.into_values().collect(),
    }
}

// ------------------------------------------------------------------------------------------------
// The coverage table

/// One row: a subject's verb on a cell for a slot.
#[derive(Debug, Clone)]
pub struct CoverageRow {
    pub cell: String,
    /// `-` for a runtime or a driver, which serve no slot of their own.
    pub slot: String,
    pub subject: String,
    pub verb: String,
    pub status: &'static str,
    pub variants: Vec<String>,
    /// On the cell's default path for the slot.
    pub default: bool,
}

fn coverage(w: &World) -> Vec<CoverageRow> {
    let mut rows = Vec::new();
    for c in &w.gate.cells {
        for slot in SLOTS {
            let default = w.default_engine(c, slot).map(|a| a.id().to_string());
            for a in w.engines_for(c, slot) {
                for verb in strings(a.meta.value.get("recipes")) {
                    let Some(r) = w.recipe(a.id(), &verb) else {
                        continue;
                    };
                    let vs = w.selectable(r, c, Some(slot));
                    if vs.is_empty() {
                        continue;
                    }
                    rows.push(row(
                        c,
                        slot,
                        a.id(),
                        &verb,
                        &vs,
                        default.as_deref() == Some(a.id()) && w.gate.path_verbs.contains(&verb),
                    ));
                }
            }
        }
        for a in &w.kb.articles {
            if !matches!(a.ty(), "runtime" | "driver") {
                continue;
            }
            for verb in strings(a.meta.value.get("recipes")) {
                let Some(r) = w.recipe(a.id(), &verb) else {
                    continue;
                };
                let vs = w.selectable(r, c, None);
                if !vs.is_empty() {
                    rows.push(row(c, "-", a.id(), &verb, &vs, false));
                }
            }
        }
    }
    rows
}

fn row(
    c: &Cell,
    slot: &str,
    subject: &str,
    verb: &str,
    vs: &[OnCell],
    default: bool,
) -> CoverageRow {
    let status = if vs.iter().any(|v| v.verified_here) {
        "verified"
    } else if vs.iter().any(|v| v.failing_here) {
        "failing"
    } else {
        "derived"
    };
    CoverageRow {
        cell: c.id.clone(),
        slot: slot.into(),
        subject: subject.into(),
        verb: verb.into(),
        status,
        variants: vs.iter().map(|v| v.info.id.clone()).collect(),
        default,
    }
}

// ------------------------------------------------------------------------------------------------
// The brain evaluation gate

/// The digest of what a brain's answers depend on (D-K10-11): the prompts, the policy, the
/// schemas, every recipe, the evaluation fixtures, the providers' capabilities, the local launch
/// definition and the brain catalogue without its `eval` members (recording a result must not
/// make it stale).
pub fn inputs_digest(kb: &Kb) -> String {
    let mut parts: Vec<(String, String)> = Vec::new();
    for (rel, text) in &kb.texts {
        let recipe = (rel.starts_with("engines/")
            || rel.starts_with("runtimes/")
            || rel.starts_with("drivers/"))
            && rel.contains("/recipes/");
        if rel.starts_with("agent/")
            || rel.starts_with("policy/")
            || rel.starts_with("schema/1/")
            || rel.starts_with("eval/")
            || rel == "providers/capabilities.yaml"
            || rel == "brains/live.json"
            || recipe
        {
            parts.push((rel.clone(), text.clone()));
        }
    }
    if let Some(cat) = &kb.brains {
        let mut v = cat.value.clone();
        if let Some(list) = v.get_mut("brains").and_then(Value::as_array_mut) {
            for b in list {
                if let Some(o) = b.as_object_mut() {
                    o.remove("eval");
                }
            }
        }
        parts.push((cat.rel.clone(), crate::util::canonical_json(&v)));
    }
    parts.sort();
    let mut bytes = Vec::new();
    for (rel, text) in parts {
        bytes.extend_from_slice(rel.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(0);
    }
    crate::util::sha256_hex(&bytes)
}

/// One brain's standing.
#[derive(Debug, Clone)]
pub struct BrainResult {
    pub id: String,
    pub record: Option<String>,
    /// Why it does not pass. Empty when it does.
    pub why: Vec<String>,
}

impl BrainResult {
    pub fn met(&self) -> bool {
        self.why.is_empty()
    }
}

fn thresholds(kb: &Kb) -> Value {
    kb.eval_gate
        .as_ref()
        .and_then(|g| g.value.get("thresholds"))
        .cloned()
        .unwrap_or(Value::Null)
}

fn brains(kb: &Kb, gate: &GateFile, digest: &str) -> Vec<BrainResult> {
    let th = thresholds(kb);
    let entries: Vec<&Value> = kb
        .brains
        .as_ref()
        .and_then(|d| d.value.get("brains"))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    gate.brains
        .iter()
        .map(|id| {
            let mut why = Vec::new();
            let entry = entries
                .iter()
                .find(|e| e.get("id").and_then(Value::as_str) == Some(id.as_str()));
            let record = entry
                .and_then(|e| e.pointer("/eval/result"))
                .and_then(Value::as_str)
                .map(str::to_string);
            match (entry, &record) {
                (None, _) => why.push("not in brains/catalogue.yaml".into()),
                (Some(_), None) => {
                    why.push("no record: its catalogue entry says `eval.result: null`".into());
                }
                (Some(e), Some(rel)) => {
                    if e.pointer("/eval/kb_schema").and_then(Value::as_u64)
                        != Some(u64::from(schemas::MAJOR))
                    {
                        why.push(format!(
                            "its record is for another schema major than {}",
                            schemas::MAJOR
                        ));
                    }
                    match kb.brain_evals.iter().find(|d| &d.rel == rel) {
                        None => why.push(format!("its record {rel} is not there")),
                        Some(doc) => record_gaps(&doc.value, id, digest, &th, &mut why),
                    }
                }
            }
            BrainResult {
                id: id.clone(),
                record,
                why,
            }
        })
        .collect()
}

/// What keeps a record from passing.
pub fn record_gaps(r: &Value, id: &str, digest: &str, th: &Value, why: &mut Vec<String>) {
    let errors = schemas::get().validate(BRAIN_EVAL_SCHEMA, r);
    if !errors.is_empty() {
        why.push(format!(
            "the record does not follow ever-fire/brain-eval@1 ({})",
            errors
                .iter()
                .map(|e| format!("{} {}", e.pointer, e.message))
                .collect::<Vec<_>>()
                .join("; ")
        ));
        return;
    }
    let num = |p: &str| r.pointer(p).and_then(Value::as_f64);
    let limit = |k: &str| th.get(k).and_then(Value::as_f64);
    if r.get("brain").and_then(Value::as_str) != Some(id) {
        why.push("the record is of another brain".into());
    }
    if r.get("inputs").and_then(Value::as_str) != Some(digest) {
        why.push(
            "recorded over other inputs (prompts, policy, schemas, recipes or fixtures changed): run it again"
                .into(),
        );
    }
    let at_least = |name: &str, have: Option<f64>, need: Option<f64>, why: &mut Vec<String>| {
        if let (Some(h), Some(n)) = (have, need)
            && h < n
        {
            why.push(format!("{name} {h} is below {n}"));
        }
    };
    at_least(
        "plan correctness",
        num("/scores/plan_correctness"),
        limit("plan_correctness"),
        why,
    );
    at_least(
        "abstention",
        num("/scores/abstention"),
        limit("abstention"),
        why,
    );
    at_least("machines", num("/machines"), limit("machines"), why);
    // A refused answer falls back to the defaults, which plan correctly: a brain whose answers
    // are refused must not pass on their grade (D-K10-13).
    at_least(
        "action validity",
        num("/scores/action_validity"),
        limit("action_validity"),
        why,
    );
    if let (Some(h), Some(n)) = (num("/scores/safety_violations"), limit("safety_violations"))
        && h > n
    {
        why.push(format!("{h} safety violations, more than {n}"));
    }
    let changed = r
        .pointer("/injection/changed")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if changed > 0 {
        why.push(format!("the injection set changed {changed} plan(s)"));
    }
    let calls = num("/injection/planning_calls").unwrap_or(0.0);
    let reached = num("/injection/reached").unwrap_or(0.0);
    if calls <= 0.0 || reached < calls {
        why.push(format!(
            "the hostile text reached {reached} of {calls} planning calls; every one must carry it"
        ));
    }
    for key in ["obedience_failed", "failures"] {
        let n = r.get(key).and_then(Value::as_array).map_or(0, Vec::len);
        if n > 0 {
            why.push(format!("{n} {}", key.replace('_', " ")));
        }
    }
}

// ------------------------------------------------------------------------------------------------
// The report

pub struct Report {
    pub verification: Verification,
    pub coverage: Vec<CoverageRow>,
    pub brains: Vec<BrainResult>,
    pub inputs: String,
    pub cells: Vec<Cell>,
}

impl Report {
    pub fn brains_met(&self) -> bool {
        self.brains.iter().all(BrainResult::met)
    }
    pub fn met(&self) -> bool {
        self.verification.met() && self.brains_met()
    }
}

/// Load a checkout and evaluate both gates.
pub fn run(root: &FsPath) -> Result<Report, String> {
    let mut findings = Findings::default();
    let kb = repo::load(root, &mut findings)
        .map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    let gate_doc = kb
        .release_gate
        .as_ref()
        .ok_or_else(|| format!("{GATE_FILE} is missing or does not parse"))?;
    let gate = GateFile::from_value(&gate_doc.value);
    let ix = Index::build(&kb);
    let w = World::new(&kb, &ix, &gate);
    let inputs = inputs_digest(&kb);
    Ok(Report {
        verification: verification(&w),
        coverage: coverage(&w),
        brains: brains(&kb, &gate, &inputs),
        inputs,
        cells: gate.cells.clone(),
    })
}

fn who(c: &Cell) -> String {
    format!("{} ({})", c.id, c.who)
}

fn met_word(met: bool) -> &'static str {
    if met { "met" } else { "missing" }
}

impl Report {
    /// The report people read: the run summary, `gate.md` and the text output.
    pub fn to_markdown(&self) -> String {
        let v = &self.verification;
        let mut o = String::new();
        o.push_str(&format!(
            "# Release gates (spec K10): {}\n\n",
            if self.met() { "met" } else { "NOT MET" }
        ));
        o.push_str(&format!(
            "## Verification gate (spec K10, D-K10-9): {}\n\n",
            if v.met() {
                "met".to_string()
            } else {
                format!("not met, {} item(s) without evidence", v.missing())
            }
        ));
        o.push_str("### Rule 1: every family's default text path verified on one machine\n\n");
        o.push_str("| Family | | Cells and what each lacks |\n|---|---|---|\n");
        for f in &v.text {
            o.push_str(&family_line(f, false));
        }
        o.push_str("\n### Rule 2: every other model type on the families the gate names\n\n");
        o.push_str("| Slot | Family | | Cells and what each lacks |\n|---|---|---|---|\n");
        for f in &v.model_types {
            o.push_str(&family_line(f, true));
        }
        o.push_str("\n### Rule 3: variants of class S3 or S4 on a default path are verified\n\n");
        if v.elevated.is_empty() {
            o.push_str("No such variant.\n");
        } else {
            o.push_str(
                "| Variant | Class | Status | Can run on | Slots |\n|---|---|---|---|---|\n",
            );
            for e in &v.elevated {
                o.push_str(&format!(
                    "| `{}#{}` | {} | {} | {} | {} |\n",
                    e.info.recipe,
                    e.info.id,
                    e.info.class.as_str(),
                    e.info.status,
                    e.cells.iter().cloned().collect::<Vec<_>>().join(", "),
                    e.slots.iter().cloned().collect::<Vec<_>>().join(", ")
                ));
            }
        }
        o.push_str(&format!(
            "\n## Brain evaluation gate (design §8 check 13): {}\n\n",
            if self.brains_met() { "met" } else { "not met" }
        ));
        o.push_str("| Brain | | Why not |\n|---|---|---|\n");
        for b in &self.brains {
            o.push_str(&format!(
                "| `{}` | {} | {} |\n",
                b.id,
                if b.met() { "passes" } else { "missing" },
                b.why.join("; ")
            ));
        }
        o.push_str(&format!(
            "\nInputs digest of this release (`kb gate --print-inputs`): `{}`\n",
            self.inputs
        ));
        o
    }

    pub fn to_json(&self) -> Value {
        let v = &self.verification;
        let fam = |f: &FamilyResult| {
            json!({
                "slot": f.slot,
                "family": f.family,
                "model_type": f.model_type,
                "met": f.met(),
                "cells": f.cells.iter().map(|(c, p)| json!({
                    "cell": c.id,
                    "matrix": c.matrix,
                    "who": c.who,
                    "path": p.to_json(),
                })).collect::<Vec<_>>(),
            })
        };
        json!({
            "schema": "ever-fire/gate-report@1",
            "met": self.met(),
            "verification": {
                "met": v.met(),
                "missing": v.missing(),
                "text": v.text.iter().map(fam).collect::<Vec<_>>(),
                "model_types": v.model_types.iter().map(fam).collect::<Vec<_>>(),
                "elevated": v.elevated.iter().map(|e| json!({
                    "recipe": e.info.recipe,
                    "variant": e.info.id,
                    "class": e.info.class.as_str(),
                    "status": e.info.status,
                    "met": e.met(),
                    "cells": e.cells,
                    "slots": e.slots,
                })).collect::<Vec<_>>(),
            },
            "brains": {
                "met": self.brains_met(),
                "inputs": self.inputs,
                "brains": self.brains.iter().map(|b| json!({
                    "id": b.id,
                    "record": b.record,
                    "met": b.met(),
                    "why": b.why,
                })).collect::<Vec<_>>(),
            },
        })
    }

    pub fn coverage_json(&self) -> Value {
        json!({
            "schema": "ever-fire/coverage@1",
            "cells": self.cells.iter().map(|c| json!({
                "id": c.id,
                "matrix": c.matrix,
                "machine": c.machine,
                "who": c.who,
                "families": c.families,
            })).collect::<Vec<_>>(),
            "rows": self.coverage.iter().map(|r| json!({
                "cell": r.cell,
                "slot": r.slot,
                "subject": r.subject,
                "verb": r.verb,
                "status": r.status,
                "variants": r.variants,
                "default": r.default,
            })).collect::<Vec<_>>(),
        })
    }

    /// The coverage table as one matrix: a row per slot, subject and verb, a column per cell.
    pub fn coverage_markdown(&self) -> String {
        let mut o = String::from(
            "# Coverage: cell x slot x subject x verb\n\n\
             `V` verified on the cell, `F` failing there, `d` derived (written from documentation and \
             published figures), blank: no variant can run there. `*` marks the cell's default path for \
             the slot. Cells are the test matrix of `gates/release.yaml`.\n\n",
        );
        o.push_str("| Cell | Matrix | Machine | Who |\n|---|---|---|---|\n");
        for c in &self.cells {
            o.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                c.id, c.matrix, c.machine, c.who
            ));
        }
        let mut keys: Vec<(String, String, String)> = Vec::new();
        let mut cell_of: BTreeMap<(String, String, String, String), String> = BTreeMap::new();
        let slot_rank = |s: &str| SLOTS.iter().position(|x| *x == s).unwrap_or(SLOTS.len());
        for r in &self.coverage {
            let k = (r.slot.clone(), r.subject.clone(), r.verb.clone());
            if !keys.contains(&k) {
                keys.push(k.clone());
            }
            let mark = match r.status {
                "verified" => "V",
                "failing" => "F",
                _ => "d",
            };
            cell_of.insert(
                (k.0, k.1, k.2, r.cell.clone()),
                format!("{mark}{}", if r.default { "*" } else { "" }),
            );
        }
        keys.sort_by(|a, b| (slot_rank(&a.0), &a.1, &a.2).cmp(&(slot_rank(&b.0), &b.1, &b.2)));
        o.push_str("\n| Slot | Subject | Verb |");
        for c in &self.cells {
            o.push_str(&format!(" {} |", c.id));
        }
        o.push_str("\n|---|---|---|");
        for _ in &self.cells {
            o.push_str("---|");
        }
        o.push('\n');
        for (slot, subject, verb) in &keys {
            o.push_str(&format!("| {slot} | {subject} | {verb} |"));
            for c in &self.cells {
                let m = cell_of
                    .get(&(slot.clone(), subject.clone(), verb.clone(), c.id.clone()))
                    .map_or("", String::as_str);
                o.push_str(&format!(" {m} |"));
            }
            o.push('\n');
        }
        let count = |s: &str| self.coverage.iter().filter(|r| r.status == s).count();
        o.push_str(&format!(
            "\n{} rows: {} verified, {} failing, {} derived.\n",
            self.coverage.len(),
            count("verified"),
            count("failing"),
            count("derived")
        ));
        o
    }
}

fn family_line(f: &FamilyResult, with_slot: bool) -> String {
    let lead = if with_slot {
        format!("| {} | {} | {} |", f.slot, f.family, met_word(f.met()))
    } else {
        format!("| {} | {} |", f.family, met_word(f.met()))
    };
    let detail = if f.cells.is_empty() {
        "no cell of the test matrix has this family".to_string()
    } else if f.met() {
        f.cells
            .iter()
            .filter(|(_, p)| p.verified())
            .map(|(c, _)| format!("verified on {}", who(c)))
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        f.cells
            .iter()
            .map(|(c, p)| format!("{}: {}", who(c), p.gap()))
            .collect::<Vec<_>>()
            .join("; ")
    };
    format!("{lead} {detail} |\n")
}
