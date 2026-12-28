#!/usr/bin/env bash
# Fire reads it first (DECISIONS.md K-52, CONTRIBUTING.md "The two repositories").
#
# Gives a Fire binary releases compiled from this tree and says whether it reads them:
#
#   1. the tree as it is;
#   2. the tree with one curated model put under each restricting class of policy/licences.yaml
#      in turn, so that Fire has to read the licence policy for a model it would otherwise plan.
#
# A release is read when Fire verifies and unpacks it, makes a plan from it, states no problem
# about something it could not read, and names the model under test in the plan: chosen, among
# the others, or kept out for a reason it gives. A model that is in the tree and nowhere in the
# plan is an entry Fire dropped without a word, and that fails too.
#
# With the tree as it is, Fire also probes this machine (facts only, reads only, under a second)
# and the check says which items of the release's scan the probe left out: `unknown[]` entries
# `scan[<id>]` with SCAN_ITEM_UNREADABLE or SCAN_LAYOUT_UNKNOWN. These are notes, not failures:
# an older Fire leaves out an item it cannot read and reads the rest. A Fire that reads one
# probe only, for one, reads an item's `liveness` as one probe and leaves out an item that lists
# several, falling back to its own entry for that engine.
#
# The check reads what the plan says, not only that there is one. A plan was made from the
# release that carried four new licence classes on 2026-11-20, and it chose what it had chosen
# before; it also said POLICY_UNREADABLE, and nobody read that line.
#
# Run it before merging a change to anything Fire reads with a closed list of words: a schema's
# list, a policy file, the shape of a recipe or of a service definition.
#
#   tools/fire-reads-it.sh [--live] <fire binary> [<kb binary>]
#
# Fire plans for a recorded machine by default: eval/profiles/this-machine-full.json, a profile
# `fire probe` wrote, or the one FIRE_READS_IT_PROFILE names. A plan for the machine the check runs
# on depends on how busy it is: on 2026-11-27 the probe of a loaded workstation saw 1.28 GiB of
# memory available, Fire could not plan (plan_incomplete), and the check failed on a release Fire
# reads. A recorded profile is the same machine on every run, so a failure is the release's.
#
#   --live   probe this machine instead, as `fire plan` does without a profile. A failure then may
#            be the machine's: read the plan's error before you blame the release.
#
# Everything is written to a temporary folder that is removed at the end, the throw-away signing
# key included; nothing is written into the checkout, and nothing is sent anywhere.
set -euo pipefail

usage='usage: tools/fire-reads-it.sh [--live] <fire binary> [<kb binary>]'
live=0
case "${1:-}" in
  --live) live=1; shift ;;
  -h|--help) sed -n '2,/^set -euo pipefail$/{/^set /d;s/^# \{0,1\}//;p}' "$0"; exit 0 ;;
esac
fire="${1:?$usage}"
root="$(cd "$(dirname "$0")/.." && pwd)"
kb="${2:-$root/tools/target/debug/kb}"
profile="${FIRE_READS_IT_PROFILE:-$root/eval/profiles/this-machine-full.json}"
if [ "$live" -eq 1 ]; then
  machine=()
else
  [ -f "$profile" ] || { echo "FAIL: no recorded profile at $profile; name one with FIRE_READS_IT_PROFILE, or pass --live"; exit 1; }
  machine=(--profile "$profile")
fi
model="${FIRE_READS_IT_MODEL:-models/qwen3-5/qwen3-5-2b.md}"
# What a Fire says when it met something of the release it cannot read.
unread='(POLICY|CATALOG|ENTRY|FAMILY|PRIOR|RELEASE|MANIFEST)_UNREADABLE|LICENCE_CLASS_UNKNOWN|RECIPE_INVALID'

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0

tree() { # <name> [<pathspec to leave out>...]: a copy of the checkout's content, without the tools
  local name="$1"; shift
  mkdir -p "$work/$name"
  (cd "$root" && git ls-files -z -- . ':!tools' "$@" | xargs -0 cp --parents -t "$work/$name")
}

release() { # <name> <number>: compile, sign, sync, plan, and read what the plan says
  local name="$1" number="$2" out="$work/$1-out" state="$work/$1-state"
  if ! "$kb" compile --root "$work/$name" --channel edge --release "$number" \
      --commit 0000000000000000000000000000000000000000 --source-date-epoch "$(date +%s)" \
      --out "$out" > "$work/$name-compile.log" 2>&1; then
    echo "FAIL $name: the tree does not compile"; tail -n 5 "$work/$name-compile.log"; failed=1; return
  fi
  "$kb" sign --manifest "$out/manifest.json" --role dev --key-file "$work/keys/throwaway.key" > /dev/null
  export FIRE_STATE_DIR="$state"
  "$fire" state init > /dev/null 2>&1
  if ! "$fire" kb sync --kb-source "$out" --kb-keys "$work/pub" --channel edge > "$work/$name-sync.log" 2>&1; then
    echo "FAIL $name: Fire refuses the release"; tail -n 3 "$work/$name-sync.log"; failed=1; return
  fi
  if ! "$fire" plan ${machine[@]+"${machine[@]}"} --intent balanced --json > "$work/$name-plan.json" 2> "$work/$name-plan.err"; then
    echo "FAIL $name: Fire cannot plan from the release"; tail -n 3 "$work/$name-plan.err"; failed=1; return
  fi
  local said="" why=""
  said="$(grep -ohE "$unread" "$work/$name-plan.json" "$work/$name-plan.err" | sort | uniq -c | awk '{ printf "%s (%s) ", $2, $1 }' || true)"
  [ -z "$said" ] || why="Fire says $said"
  if ! grep -q "\"$model_id\"" "$work/$name-plan.json"; then
    why="${why:+$why- }the plan does not name $model_id"
  fi
  if [ -n "$why" ]; then
    echo "FAIL $name: $why"; failed=1
  else
    echo "ok   $name"
  fi
}

mkdir -p "$work/keys" "$work/pub"
"$kb" keygen --out-dir "$work/keys" --name throwaway > /dev/null
cp "$work/keys/throwaway.pub" "$work/pub/dev-throwaway.pub"
"$fire" version | head -n 1
if [ "$live" -eq 1 ]; then echo "machine: this one, probed (--live)"; else echo "machine: ${profile#"$root"/}"; fi

grep -q 'commercial: yes, restricted: none' "$root/$model" \
  || { echo "FAIL: $model is not a permissive curated model; name one with FIRE_READS_IT_MODEL"; exit 1; }
model_id="$(sed -n 's/^id: //p' "$root/$model" | head -n 1)"
[ -n "$model_id" ] || { echo "FAIL: $model states no id"; exit 1; }
prefix="$(basename "$model" .md)."
family="$(dirname "$model")/family.md"

scan_notes() { # <name>: probe this machine with the release of <name>, and say what of its scan it left out
  local name="$1"
  export FIRE_STATE_DIR="$work/$name-state"
  if ! "$fire" probe --json > "$work/$name-probe.json" 2> "$work/$name-probe.err"; then
    echo "note $name: fire probe failed, so what it reads of the scan was not looked at"
    tail -n 3 "$work/$name-probe.err"; return
  fi
  local entry id detail
  # unknown[] entries, one a line: {"fact":"scan[<id>]…","reason":…,"detail":"<CODE>: …"}.
  grep -oE '\{"fact":"scan\[[^]]*\][^{}]*\}' "$work/$name-probe.json" \
    | grep -E '"detail":"(SCAN_ITEM_UNREADABLE|SCAN_LAYOUT_UNKNOWN)' \
    | while IFS= read -r entry; do
        id="$(printf '%s' "$entry" | sed 's/^{"fact":"scan\[\([^]]*\)\].*/\1/')"
        detail="$(printf '%s' "$entry" | sed 's/.*"detail":"\([^"]*\)".*/\1/')"
        echo "note $name: Fire leaves out $id ($detail) and reads the rest of the scan;" \
          "expected of an older Fire, not a failure"
      done || true
}

# 1. The tree as it is.
tree plain
release plain 1
scan_notes plain

# 2. One curated model under each restricting class. The candidates take no part in what a plan
#    reads, and leaving them out makes each of these a few seconds.
number=1
for class in $(sed -n 's/^  - id: //p' "$root/policy/licences.yaml" | grep -vE '^(permissive|mixed)$'); do
  number=$((number + 1))
  name="restricted-$class"
  case "$class" in non-commercial|research-only) commercial=no ;; *) commercial=limited ;; esac
  tree "$name" ':!candidates'
  sed -i "s/commercial: yes, restricted: none/commercial: $commercial, restricted: $class/" "$work/$name/$model"
  sed -i 's/^licence_class: permissive$/licence_class: mixed/' "$work/$name/$family"
  for pins in "$work/$name"/artifacts/*.yaml; do
    awk -v prefix="$prefix" -v class="$class" '
      /^- id: / { inside = (index($3, prefix) == 1) }
      inside && $0 ~ /^[ ]*restricted: none$/ { sub(/restricted: none/, "restricted: " class) }
      { print }
    ' "$pins" > "$pins.new" && mv "$pins.new" "$pins"
  done
  release "$name" "$number"
done

if [ "$failed" -ne 0 ]; then
  echo "Fire does not read this tree: the change waits for the Fire that does (DECISIONS.md K-52)."
  exit 1
fi
echo "Fire reads this tree."
