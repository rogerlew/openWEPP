# Reynolds Mountain East owner archive review

Static read-only review of the owner-supplied archive:

`Dataset_for_Soil_Properties_of_Reynolds_Mountain_East_a_Subcatchment_of_Reynolds_Creek_Idaho_Patton_03072019.zip`

- SHA-256: `5b84775f94b0a6d3b742a449e642d04caa2d22348ca753a89ac34782280f8fb4`
- DOI: <https://doi.org/10.18122/B29T3T>
- Members: `MetaDATA_03072019.csv`, `Patton_DOI_ReynoldsMountainEast_03072019.xlsx`, `readme.txt`, `RME Soil Pits_03072019.csv`, `RME Soil Samples_03072019.csv`.

The workbook/CSV soil-sample schema has 78 populated samples from 10 named pits (the CSV contains trailing blank rows). Depths are in metres, with horizons generally extending from surface to 1.52 m (some deepest intervals lack properties). The data contain texture, coarse/fine fractions, particle density, measured/modeled bulk density, pH, electrical conductivity, organic/inorganic C, N and SOM. A row named Douglas Fir NRP 1 Litter reports carbon/organic-matter measurements but lacks bounded depth and the complete native litter tuple. The tables contain no soil thermal conductivity, soil heat capacity, water-retention curve, suction, or Brooks-Corey `b` fields. Electrical `Conductivity (?m)` is a 2:1 water:soil laboratory conductivity field, not thermal conductivity.

Native mapping: measured/modelled bulk density and particle density are contextual inputs only; they do not directly fill `soil_solid_heat_capacity_j_m3_k`, `soil_solid_k_w_m_k`, or `soil_dry_k_w_m_k`. Texture and horizons could support a separately qualified provider parameterization, but no such derivation is performed here. The archive has no timestamped initial water/temperature state; the separate Reynolds soil-temperature/moisture archives remain needed for initial-state support.

Machine-readable column/missingness evidence is in `schema-review.json`.

Material-basis clarification: metadata defines Particle Density as the density of coarse (>2 mm) particles, not whole-soil solids. It cannot be paired directly with total bulk density to derive total porosity. The fine-fraction bulk-density definition and numerical values also require reconciliation before use.
