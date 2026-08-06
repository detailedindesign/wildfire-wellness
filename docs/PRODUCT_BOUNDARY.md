# Wildfire Wellness Product Boundary

## Release statement

> Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.

Wildfire Wellness is labeled **"Wildfire Wellness - General Wellness Software Package."** The project is designed around FDA general-wellness policy boundaries. See the [FDA general-wellness policy guidance](https://www.fda.gov/regulatory-information/search-fda-guidance-documents/general-wellness-policy-low-risk-devices). It must not be described as FDA-approved, FDA-cleared, FDA-certified, FDA compliant, FDA evaluated, or as having any comparable regulatory status.

This is software, not a dietary supplement. Do not use dietary-supplement-specific disclaimer language for this package.

## Included general-wellness scope

The package may provide user-controlled journaling, voluntary check-ins, routines and goals, general educational material, personal data export/deletion, and descriptive personal trends. It must not state or imply that any feature helps, works, provides an advantage, or produces an outcome.

## Read-only hardware data

Compatible third-party hardware is external to this package and may only provide user-authorized, one-way data imports. The supported `WellnessReading` shape is:

- `source`
- `timestamp`
- `value`
- `unit`
- `user_label`

Imported readings may be shown only as raw values or descriptive trends. They must not receive condition-specific interpretation, risk scores, predictions, recommendations, health flags, alerts, automatic actions, or device commands.

The package must reject connector capabilities for commands, configuration changes, stimulation, device control, bidirectional exchange, clinical-resource interfaces, and condition-specific interpretation.

## Excluded functionality

Do not add clinical records, clinical-system connectivity, treatment workflows, medication features, clinical assessments, telehealth, billing, clinical AI advice, disease-specific prediction, or device-control capability to this package.

## Downstream responsibility and project name

This repository is licensed under Apache-2.0 and provided on an "AS IS" basis. Its contributors make no warranty or representation beyond the license. Downstream users determine their own use, deployment, hardware compatibility, privacy, security, and applicable obligations. These notices do not claim to transfer, waive, or eliminate legal responsibility where law does not permit it.

"Wildfire Wellness" is a working project name pending independent trademark and confusion review. No public publishing, domain selection, or branding decision should rely on this name until that review is complete.
