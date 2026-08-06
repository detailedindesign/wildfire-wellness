[CmdletBinding()]
param(
    [string]$Root
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Root)) {
    $Root = Join-Path -Path (Split-Path -Parent $PSCommandPath) -ChildPath '..'
}
$resolvedRoot = (Resolve-Path -LiteralPath $Root).Path

$requiredLabel = 'Wildfire Wellness - General Wellness Software Package'
$approvedStatement = 'Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.'
$boundaryDocument = Join-Path $resolvedRoot 'docs/PRODUCT_BOUNDARY.md'

if (-not (Test-Path -LiteralPath $boundaryDocument -PathType Leaf)) {
    throw 'Missing required product-boundary document: docs/PRODUCT_BOUNDARY.md'
}

$boundaryContents = [System.IO.File]::ReadAllText($boundaryDocument)
if (-not $boundaryContents.Contains($requiredLabel)) {
    throw 'The required product label is missing from docs/PRODUCT_BOUNDARY.md.'
}

if (-not $boundaryContents.Contains($approvedStatement)) {
    throw 'The exact approved release statement is missing from docs/PRODUCT_BOUNDARY.md.'
}

# The scan intentionally targets product-facing copy and public interfaces. Policy
# documents and test fixtures need to name prohibited concepts in order to forbid
# them, so they are checked by review rather than this lexical gate.
$excludedFiles = @(
    'docs/PRODUCT_BOUNDARY.md',
    'docs/LEGACY_SNAPSHOT.md',
    'CONTRIBUTING.md',
    'SECURITY.md',
    'LICENSE',
    'NOTICE',
    'scripts/verify_claim_boundary.sh',
    'scripts/verify_claim_boundary.ps1'
)
$excludedPrefixes = @('.git/', '.github/', 'target/')

function Test-ScannablePath {
    param([string]$Relative)

    return $Relative -eq 'README.md' -or
        $Relative -eq 'Cargo.toml' -or
        $Relative -match '^crates/[^/]+/Cargo\.toml$' -or
        $Relative -match '^crates/[^/]+/src/.+\.rs$' -or
        $Relative -eq 'docs/INSTALL.md' -or
        $Relative -eq 'docs/HARDWARE_IMPORT.md' -or
        $Relative -match '^public/.+\.(html|css|js|jsx|ts|tsx|json)$'
}

$forbiddenPatterns = @(
    'PTSD|therap(y|ies|eutic)|symptom(s)?|treat(ment|ing|ed|s)?|diagnos(e|es|ed|ing|is|tic)|cure(s|d)?|mitigat(e|es|ed|ing|ion)|prevent(ion|ing|ed|s)?|clinical|patient|medication|prescrib(e|es|ed|ing)|FHIR|EHR|EMDR|telehealth|billing|EVV',
    'FDA[\s-]?(approved|cleared|certified|compliant)|HIPAA[\s-]?(approved|cleared|certified|compliant)',
    'condition|disease',
    '(device|hardware)[\s_-]*(command|control|settings?|configuration|stimulation|actuat(e|ion|or)?)|(command|control|settings?|configuration|stimulation|actuat(e|ion|or)?)[\s_-]*(device|hardware)',
    '(risk|health)[\s_-]*(score|flag|alert|prediction)|(score|flag|alert|prediction)[\s_-]*(risk|health)',
    'automated[\s_-]*actions?|AI[\s_-]*(advice|assistant|recommendation)|recommend(ation|ed|s|ing)?'
)
$policyNegationPattern = '(^|[\s\p{P}])(do(?:es)? not|doesn''t|don''t|must not|mustn''t|not|no|never|without|prohibit(?:ed|s|ing)?|reject(?:ed|s|ing)?|den(?:y|ied|ies|ying)|exclude(?:d|s|ing)?|cannot|can not|isn''t|aren''t|won''t)(?=$|[\s\p{P}])'

$violations = [System.Collections.Generic.List[string]]::new()
$regexOptions = [System.Text.RegularExpressions.RegexOptions]::IgnoreCase
$prunedDirectories = @('.git', '.github', 'target')
$candidateFiles = foreach ($entry in Get-ChildItem -LiteralPath $resolvedRoot -Force) {
    if ($entry.PSIsContainer) {
        if ($prunedDirectories -contains $entry.Name) {
            continue
        }
        Get-ChildItem -LiteralPath $entry.FullName -Recurse -File
    } else {
        $entry
    }
}

foreach ($file in $candidateFiles) {
    $relative = $file.FullName.Substring($resolvedRoot.Length).TrimStart('\', '/') -replace '\\', '/'

    if ($excludedFiles -contains $relative) {
        continue
    }
    if ($relative -match '(^|/)tests/') {
        continue
    }
    if ($excludedPrefixes | Where-Object { $relative.StartsWith($_, [System.StringComparison]::Ordinal) }) {
        continue
    }
    if (-not (Test-ScannablePath $relative)) {
        continue
    }

    $contents = [System.IO.File]::ReadAllText($file.FullName).Replace($approvedStatement, '')
    $lines = $contents -split "`r?`n"
    $isRust = $file.Extension.Equals('.rs', [System.StringComparison]::OrdinalIgnoreCase)
    $inRustTestModule = $false
    for ($index = 0; $index -lt $lines.Count; $index++) {
        $line = $lines[$index]
        if ($isRust -and $line -match '^\s*#\[cfg\(test\)\]') {
            $inRustTestModule = $true
        }
        if ($inRustTestModule) {
            continue
        }
        # Rust documentation comments are explanatory policy prose. Public UI
        # text, package metadata, and API construction remain in the scan.
        if ($isRust -and $line -match '^\s*//') {
            continue
        }
        # Phrases such as "does not send commands" are required boundary language,
        # not a positive product claim or an implemented capability.
        if ([System.Text.RegularExpressions.Regex]::IsMatch($line, $policyNegationPattern, $regexOptions)) {
            continue
        }
        foreach ($pattern in $forbiddenPatterns) {
            if ([System.Text.RegularExpressions.Regex]::IsMatch($line, $pattern, $regexOptions)) {
                $violations.Add("$relative`:$($index + 1): $($line.Trim())")
                break
            }
        }
    }
}

if ($violations.Count -gt 0) {
    $violations | Sort-Object -Unique | ForEach-Object { [Console]::Error.WriteLine($_) }
    [Console]::Error.WriteLine('Claim-boundary verification failed. Remove the prohibited claim/capability or move policy-only explanatory text to an approved policy document after review.')
    exit 1
}

Write-Output 'Claim-boundary verification passed.'
