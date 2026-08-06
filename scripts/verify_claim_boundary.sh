#!/usr/bin/env bash
# Verifies that product-facing files stay within the project's general-wellness boundary.
set -euo pipefail

root="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"

if [[ ! -d "$root" ]]; then
  echo "Repository root does not exist: $root" >&2
  exit 2
fi

required_label='Wildfire Wellness - General Wellness Software Package'
approved_statement='Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.'
boundary_document="$root/docs/PRODUCT_BOUNDARY.md"

if [[ ! -f "$boundary_document" ]]; then
  echo "Missing required product-boundary document: docs/PRODUCT_BOUNDARY.md" >&2
  exit 1
fi

boundary_contents="$(<"$boundary_document")"
if [[ "$boundary_contents" != *"$required_label"* ]]; then
  echo "The required product label is missing from docs/PRODUCT_BOUNDARY.md." >&2
  exit 1
fi

if [[ "$boundary_contents" != *"$approved_statement"* ]]; then
  echo "The exact approved release statement is missing from docs/PRODUCT_BOUNDARY.md." >&2
  exit 1
fi

# The scan intentionally targets product-facing copy and public interfaces. Policy
# documents and test fixtures need to name prohibited concepts in order to forbid
# them, so they are checked by review rather than this lexical gate.
is_excluded_path() {
  case "$1" in
    .git/*|.github/*|target/*|tests/*|*/tests/*|scripts/verify_claim_boundary.sh|scripts/verify_claim_boundary.ps1|docs/PRODUCT_BOUNDARY.md|docs/LEGACY_SNAPSHOT.md|CONTRIBUTING.md|SECURITY.md|LICENSE|NOTICE)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

is_scannable_file() {
  case "$1" in
    README.md|Cargo.toml|crates/*/Cargo.toml|crates/*/src/*.rs|docs/INSTALL.md|docs/HARDWARE_IMPORT.md|public/*.html|public/*.css|public/*.js|public/*.jsx|public/*.ts|public/*.tsx|public/*.json)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

# The first group blocks medical/clinical claims and integrations. The remaining
# groups block command-capable hardware, risk/alert behavior, and advice features.
forbidden_patterns=(
  'PTSD|therap(y|ies|eutic)|symptom(s)?|treat(ment|ing|ed|s)?|diagnos(e|es|ed|ing|is|tic)|cure(s|d)?|mitigat(e|es|ed|ing|ion)|prevent(ion|ing|ed|s)?|clinical|patient|medication|prescrib(e|es|ed|ing)|FHIR|EHR|EMDR|telehealth|billing|EVV'
  'FDA[[:space:]-]?(approved|cleared|certified|compliant)|HIPAA[[:space:]-]?(approved|cleared|certified|compliant)'
  'condition|disease'
  '(device|hardware)[[:space:]_-]*(command|control|settings?|configuration|stimulation|actuat(e|ion|or)?)|(command|control|settings?|configuration|stimulation|actuat(e|ion|or)?)[[:space:]_-]*(device|hardware)'
  '(risk|health)[[:space:]_-]*(score|flag|alert|prediction)|(score|flag|alert|prediction)[[:space:]_-]*(risk|health)'
  'automated[[:space:]_-]*actions?|AI[[:space:]_-]*(advice|assistant|recommendation)|recommend(ation|ed|s|ing)?'
)

is_policy_negation_line() {
  grep -Eqi -- '(^|[[:space:][:punct:]])(do(es)? not|doesn.t|don.t|must not|mustn.t|not|no|never|without|prohibit(ed|s|ing)?|reject(ed|s|ing)?|den(y|ied|ies|ying)|exclude(d|s|ing)?|cannot|can not|isn.t|aren.t|won.t)([[:space:][:punct:]]|$)' <<< "$1"
}

violations=0
while IFS= read -r -d '' file; do
  relative="${file#"$root"/}"
  if is_excluded_path "$relative" || ! is_scannable_file "$relative"; then
    continue
  fi

  contents="$(<"$file")"
  # The required no-claim statement is a negative boundary, not a product claim.
  contents="${contents//$approved_statement/}"

  line_number=0
  in_rust_test_module=0
  while IFS= read -r line || [[ -n "$line" ]]; do
    ((line_number += 1))

    if [[ "$relative" == *.rs && "$line" =~ ^[[:space:]]*#\[cfg\(test\)\] ]]; then
      in_rust_test_module=1
    fi
    if [[ "$in_rust_test_module" -eq 1 ]]; then
      continue
    fi
    # Rust documentation comments are explanatory policy prose. Public UI text,
    # package metadata, and API construction remain in the scan.
    if [[ "$relative" == *.rs && "$line" =~ ^[[:space:]]*// ]]; then
      continue
    fi

    # Phrases such as "does not send commands" are required boundary language,
    # not a positive product claim or an implemented capability.
    if is_policy_negation_line "$line"; then
      continue
    fi

    for pattern in "${forbidden_patterns[@]}"; do
      if grep -Eqi -- "$pattern" <<< "$line"; then
        violations=1
        printf '%s:%s: %s\n' "$relative" "$line_number" "$line" >&2
        break
      fi
    done
  done <<< "$contents"
done < <(
  find "$root" \
    \( -path "$root/.git" -o -path "$root/.github" -o -path "$root/target" \) -prune -o \
    -type f -print0
)

if [[ "$violations" -ne 0 ]]; then
  cat >&2 <<'EOF'
Claim-boundary verification failed. Remove the prohibited claim/capability or move
policy-only explanatory text to an approved policy document after review.
EOF
  exit 1
fi

echo "Claim-boundary verification passed."
