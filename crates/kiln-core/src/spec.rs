//! The asset spec (`<specs>/<id>.toml`): what an asset is in the game, the
//! parts it breaks into, where each part's model comes from and which
//! material of the palette each one takes. The agent writes it; Kiln reads
//! it, checks it against the catalog and draws it as a graph.

use crate::catalog::{Catalog, Finding, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spec {
    pub asset: Asset,
    #[serde(default)]
    pub parts: Vec<Part>,
    /// Looks of the asset: only the zones that change from the base.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    /// Mount points: where the asset joins something else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors: Vec<Anchor>,
    /// Present when the asset is a character piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<Piece>,
    /// The recipe of an asset generated in the game (instead of parts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator: Option<crate::generate::Generator>,
    /// Mesh integrity rules for `verify`; their presence turns them on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<MeshRules>,
    /// Relative path of the file it was read from (set by Kiln).
    #[serde(default, skip_deserializing)]
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub name: String,
    /// The request as the person wrote it.
    #[serde(default)]
    pub asked: String,
    /// Systems of the game that use it (required when `rules.require_use`).
    #[serde(default)]
    pub used_by: Vec<String>,
    #[serde(default, rename = "where")]
    pub where_: String,
    #[serde(default)]
    pub states: Vec<String>,
    #[serde(default)]
    pub budget_tris: Option<u64>,
    /// brief | inventory | approved | built | checked | done
    #[serde(default = "brief")]
    pub status: String,
    /// What the agent says to the person: its reading of the request and its doubts.
    #[serde(default)]
    pub notes: String,
    /// The level of the tree it sits at (`asset` when left out).
    #[serde(default)]
    pub level: Option<String>,
    /// For a spec above the asset level: its children, as ids or `level:id`.
    #[serde(default)]
    pub children: Vec<String>,
    /// Animations the built GLB must carry (a rigged asset); empty when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<String>,
}

fn brief() -> String {
    "brief".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// `part/zone` -> palette key.
    #[serde(default)]
    pub materials: BTreeMap<String, String>,
}

/// A mount point of the asset: where it joins something else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub id: String,
    /// A class declared in `[anchors.<class>]` of kiln.toml.
    pub class: String,
    /// Metres from the asset's origin.
    #[serde(default)]
    pub at: [f64; 3],
    /// Degrees about X, Y and Z.
    #[serde(default)]
    pub turn: [f64; 3],
    /// The bone the anchor follows. `at` and `turn` stay in the asset frame, at rest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
}

/// A character piece: the slot it fills, the body specs it fits, the slots it hides, and for a rigid piece the bone it hangs from.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub slot: String,
    #[serde(default)]
    pub on: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hides: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub what: String,
    #[serde(default)]
    pub size_m: Option<[f64; 3]>,
    #[serde(default)]
    pub count: Option<u32>,
    /// A key of the palette (catalog material).
    #[serde(default)]
    pub material: Option<String>,
    /// Zone (material slot of the piece) -> palette key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub materials: BTreeMap<String, String>,
    #[serde(default)]
    pub moves: Option<String>,
    #[serde(default)]
    pub only_in: Vec<String>,
    pub source: Source,
    /// Where each copy stands, in metres from the asset's origin (the centre
    /// of its footprint on the ground, Y up): the centre of the copy's base.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub at: Vec<[f64; 3]>,
    /// How each copy is turned, degrees about X, Y and Z.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub turn: Vec<[f64; 3]>,
    /// The forms of a `model` part (`[[parts.shapes]]`), in metres; empty for
    /// any other kind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<crate::model::Shape>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    /// reuse | variant | search | retouch | asset | model
    pub kind: String,
    /// The catalog key of the piece it reuses or varies (`kit/piece`), or,
    /// for `asset`, the id of the spec it is made of.
    #[serde(default)]
    pub from: Option<String>,
    /// For `asset`: the colour variant of that spec it wears.
    #[serde(default)]
    pub variant: Option<String>,
    /// The search words, for `search`.
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub why: Option<String>,
}

/// The topology a built mesh must have: `[mesh]` in the spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshRules {
    #[serde(default = "one")]
    pub components: u32,
    /// Total genus over all the components.
    #[serde(default)]
    pub genus: u32,
    #[serde(default)]
    pub normals: Normals,
}

fn one() -> u32 {
    1
}

/// Which way the faces point: out of a solid or into a cavity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Normals {
    #[default]
    Outward,
    Inward,
}

pub const KINDS: [&str; 6] = ["reuse", "variant", "search", "retouch", "asset", "model"];

/// A character combination (`level = "character"` with `children`): checked, never assembled.
pub fn is_combination(s: &Spec) -> bool {
    s.asset.level.as_deref() == Some("character") && !s.asset.children.is_empty()
}

pub fn parse(text: &str) -> Result<Spec, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

/// Every spec in the folder, with a finding for each file that does not read.
pub fn load_all(
    root: &Path,
    dir: &str,
    rules: &crate::config::Rules,
    cat: &mut Catalog,
) -> Vec<Spec> {
    let mut out = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(root.join(dir))
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    files.sort();
    for f in files
        .into_iter()
        .filter(|f| f.extension().is_some_and(|e| e == "toml"))
    {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        match std::fs::read_to_string(&f)
            .map_err(|e| e.to_string())
            .and_then(|t| parse(&t))
        {
            Ok(mut s) => {
                s.file = rel;
                check(&s, rules, cat);
                out.push(s);
            }
            Err(e) => cat.findings.push(Finding {
                severity: Severity::Error,
                subject: rel,
                code: "spec_unreadable".into(),
                message: format!("ficha ilegible: {e}"),
            }),
        }
    }
    out
}

/// The ids of the specs a spec is made of, once each, in the order of its parts.
pub fn made_of(s: &Spec) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for p in s.parts.iter().filter(|p| p.source.kind == "asset") {
        if let Some(f) = p.source.from.as_deref()
            && !out.contains(&f)
        {
            out.push(f);
        }
    }
    out
}

/// The specs to assemble so that `id` can be assembled: the ones it is made
/// of, all the way down, before the ones that use them, and `id` last.
pub fn order(specs: &[Spec], id: &str) -> Result<Vec<String>, String> {
    fn visit(
        specs: &[Spec],
        id: &str,
        path: &mut Vec<String>,
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        if out.iter().any(|o| o == id) {
            return Ok(());
        }
        if let Some(i) = path.iter().position(|p| p == id) {
            let mut lp = path[i..].to_vec();
            lp.push(id.into());
            return Err(format!("«{id}» se contiene a sí mismo: {}", lp.join(" › ")));
        }
        let s = specs
            .iter()
            .find(|s| s.asset.id == id)
            .ok_or(format!("no hay ficha con id «{id}»"))?;
        path.push(id.into());
        for c in made_of(s) {
            visit(specs, c, path, out)?;
        }
        path.pop();
        out.push(id.into());
        Ok(())
    }
    let mut out = Vec::new();
    visit(specs, id, &mut Vec::new(), &mut out)?;
    Ok(out)
}

/// The specs that use `id` as a part, with how many copies each.
pub fn used_in(specs: &[Spec], id: &str) -> Vec<(String, u32)> {
    specs
        .iter()
        .filter_map(|s| {
            let n: u32 = s
                .parts
                .iter()
                .filter(|p| p.source.kind == "asset" && p.source.from.as_deref() == Some(id))
                .map(|p| p.count.unwrap_or(1).max(1))
                .sum();
            (n > 0).then(|| (s.asset.id.clone(), n))
        })
        .collect()
}

/// The checks between specs, once they are all read: a part made of a spec
/// that does not exist or of a variant it lacks, and a spec that ends up
/// inside itself.
pub fn nesting(specs: &[Spec], cat: &mut Catalog) {
    for s in specs {
        for p in s.parts.iter().filter(|p| p.source.kind == "asset") {
            let Some(from) = p.source.from.as_deref() else {
                continue;
            };
            let subject = format!("part:{}/{}", s.asset.id, p.id);
            let mut push = |code: &str, message: String| {
                cat.findings.push(Finding {
                    severity: Severity::Error,
                    subject: subject.clone(),
                    code: code.into(),
                    message,
                })
            };
            match specs.iter().find(|c| c.asset.id == from) {
                None => push("from_missing", format!("no hay ficha con id «{from}»")),
                Some(c) => {
                    if let Some(v) = &p.source.variant
                        && !c.variants.iter().any(|x| &x.id == v)
                    {
                        push(
                            "variant_missing",
                            format!("«{from}» no tiene la variante «{v}»"),
                        );
                    }
                }
            }
        }
        if let Some(pc) = &s.piece {
            for id in pc
                .on
                .iter()
                .filter(|id| !specs.iter().any(|c| &c.asset.id == *id))
            {
                cat.findings.push(Finding {
                    severity: Severity::Error,
                    subject: format!("asset:{}", s.asset.id),
                    code: "piece_on".into(),
                    message: format!("`on` nombra «{id}», que no es una ficha"),
                });
            }
        }
        if let Some(b) = s.asset.budget_tris
            && !made_of(s).is_empty()
        {
            let mut pieces = 0u64;
            let mut total = 0u64;
            for p in &s.parts {
                let n = p.count.unwrap_or(1).max(1) as u64;
                let from = p.source.from.as_deref().unwrap_or("");
                if p.source.kind == "asset" {
                    total += cat.builds.get(from).map_or(0, |r| r.tris) * n;
                } else if p.source.kind != "search"
                    && let Some(c) = cat.pieces.iter().find(|c| c.key == from)
                {
                    pieces += c.tris.unwrap_or(0) * n;
                }
            }
            total += pieces;
            // over budget with the pieces alone is already said by `check`
            if total > b && pieces <= b {
                cat.findings.push(Finding {
                    severity: Severity::Warn,
                    subject: format!("asset:{}", s.asset.id),
                    code: "budget".into(),
                    message: format!(
                        "las piezas y los assets montados que usa suman {total} triángulos, por encima de {b}"
                    ),
                });
            }
        }
        if let Err(e) = order(specs, &s.asset.id)
            && e.contains(" se contiene ")
            && e.starts_with(&format!("«{}»", s.asset.id))
        {
            cat.findings.push(Finding {
                severity: Severity::Error,
                subject: format!("asset:{}", s.asset.id),
                code: "nesting_loop".into(),
                message: e,
            });
        }
    }
}

/// The checks of a spec against the catalog.
pub fn check(s: &Spec, rules: &crate::config::Rules, cat: &mut Catalog) {
    let id = format!("asset:{}", s.asset.id);
    let mut out = Vec::new();
    let mut push = |sev, subject: String, code: &str, msg: String| {
        out.push(Finding {
            severity: sev,
            subject,
            code: code.into(),
            message: msg,
        })
    };
    if rules.require_use && s.asset.used_by.is_empty() {
        push(
            Severity::Warn,
            id.clone(),
            "no_use",
            "el proyecto pide que cada asset tenga un sistema que lo use y este no tiene ninguno"
                .into(),
        );
    }
    if s.parts.is_empty() && s.generator.is_none() && !is_combination(s) {
        push(
            Severity::Error,
            id.clone(),
            "no_parts",
            "la ficha no tiene piezas".into(),
        );
    }
    if s.generator.is_some() && !s.parts.is_empty() {
        push(
            Severity::Error,
            id.clone(),
            "generator_and_parts",
            "la ficha lleva receta y piezas: es una cosa o la otra".into(),
        );
    }
    if let Some(m) = &s.mesh {
        if m.components == 0 {
            push(
                Severity::Error,
                id.clone(),
                "mesh_components",
                "[mesh] pide 0 componentes: una malla tiene al menos una".into(),
            );
        }
        if s.generator.is_some() {
            push(
                Severity::Error,
                id.clone(),
                "mesh_on_generator",
                "[mesh] en una receta: su geometría ya la comprueba la canónica".into(),
            );
        }
    }
    let mut parts_tris = 0u64;
    for p in &s.parts {
        let subject = format!("part:{}/{}", s.asset.id, p.id);
        if !KINDS.contains(&p.source.kind.as_str()) {
            push(
                Severity::Error,
                subject.clone(),
                "source_kind",
                format!(
                    "fuente «{}» desconocida ({})",
                    p.source.kind,
                    KINDS.join(", ")
                ),
            );
        }
        match (&p.source.kind[..], &p.source.from) {
            ("reuse" | "variant" | "retouch", Some(from)) => {
                match cat.pieces.iter().find(|c| &c.key == from) {
                    Some(c) => parts_tris += c.tris.unwrap_or(0) * p.count.unwrap_or(1) as u64,
                    None => push(
                        Severity::Error,
                        subject.clone(),
                        "from_missing",
                        format!("{from} no está en el catálogo"),
                    ),
                }
            }
            ("reuse" | "variant", None) => push(
                Severity::Error,
                subject.clone(),
                "from_missing",
                "reutilizar o variar pide `from` con una pieza del catálogo".into(),
            ),
            // checked against the other specs once they are all read: `nesting`
            ("asset", Some(_)) => {}
            ("asset", None) => push(
                Severity::Error,
                subject.clone(),
                "from_missing",
                "una pieza hecha de otro asset pide `from` con el id de su ficha".into(),
            ),
            ("search", _) if p.source.query.is_none() => push(
                Severity::Warn,
                subject.clone(),
                "query_missing",
                "buscar sin palabras de búsqueda".into(),
            ),
            _ => {}
        }
        let is_model = p.source.kind == "model";
        if is_model && p.shapes.is_empty() {
            push(
                Severity::Error,
                subject.clone(),
                "model_shape",
                "una pieza `model` pide `[[parts.shapes]]` con al menos una forma".into(),
            );
        } else if !is_model && !p.shapes.is_empty() {
            push(
                Severity::Error,
                subject.clone(),
                "model_shape",
                "`shapes` solo vale en una pieza con fuente `model`".into(),
            );
        }
        if is_model && !p.shapes.is_empty() {
            let copies = crate::model::copies_problem(&p.shapes, p.count.unwrap_or(1));
            for msg in crate::model::problems(&p.shapes).into_iter().chain(copies) {
                push(Severity::Error, subject.clone(), "model_shape", msg);
            }
            let mut zones: Vec<&str> = p.shapes.iter().map(|sh| sh.zone.as_str()).collect();
            zones.sort_unstable();
            zones.dedup();
            for z in zones {
                if p.material.is_none() && !p.materials.contains_key(z) {
                    push(
                        Severity::Error,
                        subject.clone(),
                        "model_zone",
                        format!("la zona «{z}» no tiene material: ni en `materials` ni en `material`"),
                    );
                }
            }
            if let (Some(sz), Some((lo, hi))) = (p.size_m, crate::model::bounds(&p.shapes))
                && (0..3).any(|i| (sz[i] - (hi[i] - lo[i])).abs() > 0.001)
            {
                push(
                    Severity::Error,
                    subject.clone(),
                    "model_size",
                    format!(
                        "`size_m` {:.3} x {:.3} x {:.3} m no casa con las formas ({:.3} x {:.3} x {:.3} m)",
                        sz[0], sz[1], sz[2], hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]
                    ),
                );
            }
            parts_tris += crate::model::tris(&p.shapes) * p.count.unwrap_or(1) as u64;
        }
        match &p.material {
            Some(m) if !cat.materials.iter().any(|x| &x.key == m) => push(
                Severity::Warn,
                subject.clone(),
                "material_missing",
                format!("el material «{m}» no está en la paleta"),
            ),
            Some(_) if p.source.kind == "asset" => {}
            None if !matches!(&p.source.kind[..], "reuse" | "asset") && p.materials.is_empty() => {
                push(
                    Severity::Warn,
                    subject.clone(),
                    "material_unset",
                    "pieza sin material de la paleta".into(),
                )
            }
            _ => {}
        }
        if p.source.kind == "asset" && (p.material.is_some() || !p.materials.is_empty()) {
            push(
                Severity::Warn,
                subject.clone(),
                "closed_box",
                "un asset llega con sus materiales: para cambiarlos elige una de sus variantes"
                    .into(),
            );
        }
        for m in p.materials.values() {
            if !cat.materials.iter().any(|x| &x.key == m) {
                push(
                    Severity::Warn,
                    subject.clone(),
                    "material_missing",
                    format!("el material «{m}» no está en la paleta"),
                );
            }
        }
        let slots = p
            .source
            .from
            .as_ref()
            .and_then(|f| cat.pieces.iter().find(|c| &c.key == f))
            // a split piece gets its zones in Blender; the catalog cannot name them
            .filter(|c| c.split.is_none())
            .map(|c| &c.material_slots)
            .filter(|sl| !sl.is_empty());
        if let Some(slots) = slots {
            for zone in p.materials.keys().filter(|z| !slots.contains(z)) {
                push(
                    Severity::Warn,
                    subject.clone(),
                    "zone_missing",
                    format!("la pieza no tiene la zona «{zone}»"),
                );
            }
        }
        let n = p.count.unwrap_or(1) as usize;
        if !p.at.is_empty() && p.at.len() != n {
            push(
                Severity::Warn,
                subject.clone(),
                "layout_count",
                format!("{} posiciones para {n} copias", p.at.len()),
            );
        }
        if !s.asset.animations.is_empty() && n > 1 {
            push(
                Severity::Error,
                subject.clone(),
                "rig_count",
                format!(
                    "un asset con animaciones coloca cada pieza una vez; {n} copias no son posibles (una pieza con rig no se copia)"
                ),
            );
        }
        if s.piece.as_ref().is_some_and(|x| !x.on.is_empty())
            && p.at.iter().chain(&p.turn).any(|a| *a != [0.0, 0.0, 0.0])
        {
            push(
                Severity::Error,
                subject.clone(),
                "piece_at",
                "una pieza de personaje conserva el marco del cuerpo: va en el origen, sin desplazar con `at` ni girar con `turn`"
                    .into(),
            );
        }
        for st in &p.only_in {
            if !s.asset.states.contains(st) {
                push(
                    Severity::Error,
                    subject.clone(),
                    "state_unknown",
                    format!("estado «{st}» que el asset no declara"),
                );
            }
        }
        if p.source.kind == "search" {
            push(
                Severity::Info,
                subject.clone(),
                "needs_approval",
                "espera tu permiso para buscar y bajar".into(),
            );
        }
    }
    for (i, v) in s.variants.iter().enumerate() {
        if !plain_id(&v.id) {
            push(
                Severity::Error,
                id.clone(),
                "variant_id",
                format!(
                    "«{}» no vale como nombre de variante: solo letras, números, guiones y guiones bajos",
                    v.id
                ),
            );
        }
        if s.variants[..i].iter().any(|o| o.id == v.id) {
            push(
                Severity::Error,
                id.clone(),
                "variant_duplicate",
                format!("la variante «{}» está repetida", v.id),
            );
        }
        for (key, m) in &v.materials {
            let part = key.split('/').next().unwrap_or("");
            if !s.parts.iter().any(|p| p.id == part) {
                push(
                    Severity::Warn,
                    id.clone(),
                    "variant_part",
                    format!(
                        "la variante «{}» nombra la pieza «{part}», que la ficha no tiene",
                        v.id
                    ),
                );
            }
            if !cat.materials.iter().any(|x| &x.key == m) {
                push(
                    Severity::Warn,
                    id.clone(),
                    "material_missing",
                    format!("el material «{m}» no está en la paleta"),
                );
            }
        }
    }
    for (i, a) in s.anchors.iter().enumerate() {
        let subject = format!("anchor:{}/{}", s.asset.id, a.id);
        if !plain_id(&a.id) {
            push(
                Severity::Error,
                subject.clone(),
                "anchor_id",
                format!(
                    "«{}» no vale como nombre de ancla: solo letras, números, guiones y guiones bajos",
                    a.id
                ),
            );
        }
        if s.anchors[..i].iter().any(|o| o.id == a.id) {
            push(
                Severity::Error,
                subject,
                "anchor_repeated",
                format!("el ancla «{}» está repetida", a.id),
            );
        }
    }
    if let Some(b) = s.asset.budget_tris
        && parts_tris > b
    {
        push(
            Severity::Warn,
            id.clone(),
            "budget",
            format!("las piezas reutilizadas y modeladas ya suman {parts_tris} triángulos, por encima de {b}"),
        );
    }
    if let Some(g) = &s.generator {
        let palette: Vec<&str> = cat.materials.iter().map(|m| m.key.as_str()).collect();
        out.extend(crate::generate::check::check(&s.asset.id, g, s.asset.budget_tris, &palette));
    }
    cat.findings.extend(out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_hoist_example() {
        let s = parse(include_str!("../../../examples/specs/hoist.toml")).unwrap();
        assert_eq!(s.asset.id, "hoist");
        assert!(s.parts.iter().any(|p| p.source.kind == "reuse"));
    }

    const ZONES: &str = r#"
[asset]
id = "a"
name = "A"
[[parts]]
id = "beam"
what = "viga"
materials = { wood = "oak", iron = "iron" }
[parts.source]
kind = "reuse"
from = "kit/beam"
[[variants]]
id = "old"
materials = { "beam/wood" = "pine", "ghost/wood" = "oak" }
"#;

    #[test]
    fn reads_zone_materials_and_variants() {
        let s = parse(ZONES).unwrap();
        assert_eq!(s.parts[0].materials["wood"], "oak");
        assert_eq!(s.variants.len(), 1);
        assert_eq!(s.variants[0].materials["beam/wood"], "pine");
    }

    #[test]
    fn checks_zones_and_variants() {
        let piece = crate::catalog::Piece {
            key: "kit/beam".into(),
            kit: "kit".into(),
            name: "beam".into(),
            file: None,
            format: "glb".into(),
            size_m: None,
            min: None,
            tris: None,
            material_slots: vec!["wood".into()],
            split: None,
            images: None,
            licenses: vec![],
            credit: None,
            manifest: Default::default(),
            measured_by: None,
            preview: None,
            bindings: Default::default(),
        };
        let mat = |k: &str| crate::catalog::Material {
            key: k.into(),
            name: k.into(),
            source: "table".into(),
            file: String::new(),
            detail: Default::default(),
            color: None,
            albedo: None,
        };
        let mut cat = Catalog {
            project: String::new(),
            root: String::new(),
            kits: vec![],
            pieces: vec![piece],
            materials: vec![mat("oak"), mat("iron")],
            specs: vec![],
            tree: None,
            builds: Default::default(),
            content: vec![],
            findings: vec![],
        };
        check(&parse(ZONES).unwrap(), &Default::default(), &mut cat);
        let has = |c: &str| cat.findings.iter().any(|f| f.code == c);
        assert!(has("zone_missing"));
        assert!(has("material_missing"));
        assert!(has("variant_part"));
        assert!(!has("material_unset"));
        assert!(!has("variant_duplicate"));
    }

    fn model_codes(asset_extra: &str, part_extra: &str, kind: &str, shapes: &[&str]) -> Vec<(String, String)> {
        let mut text = format!(
            "[asset]\nid = \"a\"\nname = \"A\"\n{asset_extra}\n[[parts]]\nid = \"p\"\nwhat = \"pieza\"\n{part_extra}\n[parts.source]\nkind = \"{kind}\"\n"
        );
        for sh in shapes {
            text.push_str(&format!("[[parts.shapes]]\n{sh}\n"));
        }
        let mat = |k: &str| crate::catalog::Material {
            key: k.into(),
            name: k.into(),
            source: "table".into(),
            file: String::new(),
            detail: Default::default(),
            color: None,
            albedo: None,
        };
        let mut cat = Catalog {
            project: String::new(),
            root: String::new(),
            kits: vec![],
            pieces: vec![],
            materials: vec![mat("oak"), mat("iron")],
            specs: vec![],
            tree: None,
            builds: Default::default(),
            content: vec![],
            findings: vec![],
        };
        check(&parse(&text).unwrap(), &Default::default(), &mut cat);
        cat.findings.into_iter().map(|f| (f.code, f.message)).collect()
    }

    const BOX: &str = "zone = \"wood\"\nbox = [[0.0, 0.0, 0.0], [1.0, 0.5, 0.25]]";
    const PAINT: &str = "materials = { wood = \"oak\" }";

    #[test]
    fn model_part_checks_clean() {
        let codes = model_codes("", &format!("size_m = [1.0, 0.5, 0.25]\n{PAINT}"), "model", &[BOX]);
        assert!(
            !codes.iter().any(|(c, _)| c.starts_with("model_") || c == "material_unset" || c == "from_missing"),
            "{codes:?}"
        );
    }

    #[test]
    fn model_part_errors() {
        let flat = "zone = \"wood\"\nbox = [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]]";
        let other = "zone = \"cloth\"\nbox = [[0.0, 0.0, 0.0], [1.0, 0.5, 0.25]]";
        let cases: [(&str, &str, &str, &[&str], &str); 5] = [
            ("empty shapes", PAINT, "model", &[], "model_shape"),
            ("shapes on reuse", PAINT, "reuse", &[BOX], "model_shape"),
            ("broken shape", PAINT, "model", &[flat], "model_shape"),
            ("zone without material", PAINT, "model", &[BOX, other], "model_zone"),
            ("size mismatch", "size_m = [1.0, 0.5, 0.3]\nmaterials = { wood = \"oak\" }", "model", &[BOX], "model_size"),
        ];
        for (name, extra, kind, shapes, code) in cases {
            let codes = model_codes("", extra, kind, shapes);
            assert!(codes.iter().any(|(c, _)| c == code), "{name}: {codes:?}");
        }
    }

    #[test]
    fn model_shapes_count_toward_budget() {
        let shapes = [BOX; 3];
        let codes = model_codes("budget_tris = 30", &format!("count = 2\n{PAINT}"), "model", &shapes);
        assert!(codes.iter().any(|(c, _)| c == "budget"), "{codes:?}");
    }

    fn rig_spec(animations: &str, count: u32) -> String {
        format!(
            "[asset]\nid = \"a\"\nname = \"A\"\n{animations}\n[[parts]]\nid = \"body\"\nwhat = \"cuerpo\"\ncount = {count}\n[parts.source]\nkind = \"reuse\"\nfrom = \"kit/body\"\n"
        )
    }

    fn rig_codes(text: &str) -> Vec<String> {
        let mut cat = Catalog {
            project: String::new(),
            root: String::new(),
            kits: vec![],
            pieces: vec![],
            materials: vec![],
            specs: vec![],
            tree: None,
            builds: Default::default(),
            content: vec![],
            findings: vec![],
        };
        check(&parse(text).unwrap(), &Default::default(), &mut cat);
        cat.findings.into_iter().map(|f| f.code).collect()
    }

    #[test]
    fn reads_declared_animations() {
        let s = parse(&rig_spec("animations = [\"idle\", \"walk\"]", 1)).unwrap();
        assert_eq!(s.asset.animations, vec!["idle", "walk"]);
    }

    #[test]
    fn no_animations_is_empty_and_not_serialized() {
        let s = parse(&rig_spec("", 1)).unwrap();
        assert!(s.asset.animations.is_empty());
        assert!(!toml::to_string(&s).unwrap().contains("animations"));
    }

    #[test]
    fn rigged_asset_places_each_part_once() {
        let rigged = rig_spec("animations = [\"idle\"]", 2);
        assert!(rig_codes(&rigged).contains(&"rig_count".to_string()));
        assert!(!rig_codes(&rig_spec("", 2)).contains(&"rig_count".to_string()));
        let one = rig_spec("animations = [\"idle\"]", 1);
        assert!(!rig_codes(&one).contains(&"rig_count".to_string()));
    }
}

/// A name that is safe in a file name: a variant's id ends up in its GLB's.
pub fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The spec's TOML with one part's source changed (a piece brought in from a
/// site turns a `search` into a `reuse` or a `variant`). The rest of the file
/// keeps its values; comments are lost.
pub fn set_source(
    text: &str,
    part: &str,
    kind: &str,
    from: &str,
    why: &str,
) -> Result<String, String> {
    let mut doc: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let p = part_table(&mut doc, part)?;
    let src = p
        .entry("source")
        .or_insert_with(|| toml::Value::Table(Default::default()))
        .as_table_mut()
        .ok_or("source no es una tabla")?;
    src.insert("kind".into(), kind.into());
    src.insert("from".into(), from.into());
    src.insert("why".into(), why.into());
    toml::to_string(&doc).map_err(|e| e.to_string())
}

fn part_table<'a>(doc: &'a mut toml::Table, part: &str) -> Result<&'a mut toml::Table, String> {
    doc.get_mut("parts")
        .and_then(|v| v.as_array_mut())
        .and_then(|a| {
            a.iter_mut()
                .find(|p| p.get("id").and_then(|i| i.as_str()) == Some(part))
        })
        .and_then(|p| p.as_table_mut())
        .ok_or(format!("la ficha no tiene la pieza «{part}»"))
}

/// The spec's TOML with one zone's material set (empty `key` removes it): on
/// the part, or on the named variant as `part/zone`. Comments are lost.
pub fn set_material(
    text: &str,
    part: &str,
    zone: &str,
    key: &str,
    variant: Option<&str>,
) -> Result<String, String> {
    if zone.is_empty() {
        return Err("falta la zona".into());
    }
    let mut doc: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let p = part_table(&mut doc, part)?;
    if let Some(v) = variant.filter(|v| !plain_id(v)) {
        return Err(format!(
            "«{v}» no vale como nombre de variante: solo letras, números, guiones y guiones bajos"
        ));
    }
    let Some(vid) = variant else {
        edit_materials(p, zone, key)?;
        if p.get("materials").and_then(|m| m.as_table()).is_some_and(|m| m.is_empty()) {
            p.remove("materials");
        }
        return toml::to_string(&doc).map_err(|e| e.to_string());
    };
    let list = doc
        .entry("variants")
        .or_insert_with(|| toml::Value::Array(vec![]))
        .as_array_mut()
        .ok_or("variants no es una lista")?;
    let at = match list.iter().position(|v| v.get("id").and_then(|i| i.as_str()) == Some(vid)) {
        Some(i) => i,
        None => {
            let mut t = toml::Table::new();
            t.insert("id".into(), vid.into());
            list.push(toml::Value::Table(t));
            list.len() - 1
        }
    };
    let v = list[at].as_table_mut().ok_or("variante no es una tabla")?;
    edit_materials(v, &format!("{part}/{zone}"), key)?;
    toml::to_string(&doc).map_err(|e| e.to_string())
}

fn edit_materials(t: &mut toml::Table, zone: &str, key: &str) -> Result<(), String> {
    let m = t
        .entry("materials")
        .or_insert_with(|| toml::Value::Table(Default::default()))
        .as_table_mut()
        .ok_or("materials no es una tabla")?;
    if key.is_empty() {
        m.remove(zone);
    } else {
        m.insert(zone.into(), key.into());
    }
    Ok(())
}

/// The spec's TOML without the part's `materials` (its choices now live in
/// the catalog).
pub fn clear_materials(text: &str, part: &str) -> Result<String, String> {
    let mut doc: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    part_table(&mut doc, part)?.remove("materials");
    toml::to_string(&doc).map_err(|e| e.to_string())
}

#[cfg(test)]
mod source_tests {
    #[test]
    fn a_search_becomes_a_reuse() {
        let text = "[asset]\nid = \"a\"\nname = \"A\"\n\n[[parts]]\nid = \"block\"\nwhat = \"polea\"\nsize_m = [0.2, 0.3, 0.1]\n[parts.source]\nkind = \"search\"\nquery = \"wooden pulley\"\n";
        let out =
            super::set_source(text, "block", "variant", "sketchfab/pulley", "traída").unwrap();
        let s = super::parse(&out).unwrap();
        assert_eq!(s.parts[0].source.kind, "variant");
        assert_eq!(s.parts[0].source.from.as_deref(), Some("sketchfab/pulley"));
        assert_eq!(s.parts[0].source.query.as_deref(), Some("wooden pulley"));
        assert!(super::set_source(text, "nope", "reuse", "x", "").is_err());
    }

    const BASE: &str = "[asset]\nid = \"a\"\nname = \"A\"\n\n[[parts]]\nid = \"block\"\nwhat = \"polea\"\nsize_m = [0.2, 0.3, 0.1]\n[parts.source]\nkind = \"search\"\nquery = \"q\"\n";

    #[test]
    fn sets_and_removes_zone_materials() {
        let t = super::set_material(BASE, "block", "wood", "oak", None).unwrap();
        let t = super::set_material(&t, "block", "iron", "iron", None).unwrap();
        let s = super::parse(&t).unwrap();
        assert_eq!(s.parts[0].materials["wood"], "oak");
        assert_eq!(s.parts[0].materials["iron"], "iron");
        let t = super::set_material(&t, "block", "iron", "", None).unwrap();
        assert_eq!(super::parse(&t).unwrap().parts[0].materials.len(), 1);
        let t = super::set_material(&t, "block", "wood", "", None).unwrap();
        assert!(!t.contains("materials"));
        assert!(super::set_material(BASE, "nope", "wood", "oak", None).is_err());
        assert_eq!(
            super::set_material(BASE, "block", "", "oak", None).unwrap_err(),
            "falta la zona"
        );
    }

    #[test]
    fn a_variant_id_that_is_not_a_plain_name_is_refused() {
        for bad in ["a/../../x", "..", "old one", "", "ñu"] {
            assert!(
                super::set_material(BASE, "block", "wood", "pine", Some(bad)).is_err(),
                "{bad}"
            );
            assert!(!super::plain_id(bad), "{bad}");
        }
        assert!(super::plain_id("old-2_b"));
    }

    #[test]
    fn sets_and_removes_variant_materials() {
        let t = super::set_material(BASE, "block", "wood", "pine", Some("winter")).unwrap();
        let s = super::parse(&t).unwrap();
        assert_eq!(s.variants[0].id, "winter");
        assert_eq!(s.variants[0].materials["block/wood"], "pine");
        let t = super::set_material(&t, "block", "wood", "", Some("winter")).unwrap();
        let s = super::parse(&t).unwrap();
        assert_eq!(s.variants.len(), 1);
        assert!(s.variants[0].materials.is_empty());
        assert!(super::set_material(BASE, "nope", "wood", "oak", Some("w")).is_err());
    }

    #[test]
    fn clears_a_parts_materials() {
        let t = super::set_material(BASE, "block", "wood", "oak", None).unwrap();
        let t = super::clear_materials(&t, "block").unwrap();
        assert!(super::parse(&t).unwrap().parts[0].materials.is_empty());
        assert!(super::clear_materials(BASE, "nope").is_err());
    }
}

#[cfg(test)]
mod nesting_tests {
    use super::*;

    fn spec(id: &str, parts: &[(&str, &str, Option<&str>)], variants: &[&str]) -> Spec {
        let mut t = format!("[asset]\nid = \"{id}\"\nname = \"{id}\"\n");
        for (pid, from, var) in parts {
            t += &format!(
                "[[parts]]\nid = \"{pid}\"\nwhat = \"{pid}\"\ncount = 2\n[parts.source]\nkind = \"asset\"\nfrom = \"{from}\"\n"
            );
            if let Some(v) = var {
                t += &format!("variant = \"{v}\"\n");
            }
        }
        for v in variants {
            t += &format!("[[variants]]\nid = \"{v}\"\n");
        }
        parse(&t).unwrap()
    }

    #[test]
    fn assets_go_from_the_bottom_up() {
        let specs = vec![
            spec(
                "ship",
                &[("stern", "stern", None), ("bow", "bow", None)],
                &[],
            ),
            spec("stern", &[("engine", "engine", None)], &[]),
            spec("bow", &[("engine", "engine", Some("scorched"))], &[]),
            spec("engine", &[], &["scorched"]),
        ];
        assert_eq!(
            order(&specs, "ship").unwrap(),
            ["engine", "stern", "bow", "ship"]
        );
        assert_eq!(made_of(&specs[0]), ["stern", "bow"]);
        assert_eq!(
            used_in(&specs, "engine"),
            [("stern".to_string(), 2), ("bow".to_string(), 2)]
        );
        let mut cat = Catalog::default();
        nesting(&specs, &mut cat);
        assert!(cat.findings.is_empty(), "{:?}", cat.findings);
    }

    #[test]
    fn flags_missing_specs_variants_and_loops() {
        let specs = vec![
            spec("a", &[("b", "b", None), ("ghost", "ghost", None)], &[]),
            spec("b", &[("c", "c", Some("old"))], &[]),
            spec("c", &[("a", "a", None)], &[]),
        ];
        let e = order(&specs, "a").unwrap_err();
        assert!(e.contains("a › b › c › a"), "{e}");
        let mut cat = Catalog::default();
        nesting(&specs, &mut cat);
        let codes: Vec<(&str, &str)> = cat
            .findings
            .iter()
            .map(|f| (f.subject.as_str(), f.code.as_str()))
            .collect();
        assert!(codes.contains(&("part:a/ghost", "from_missing")));
        assert!(codes.contains(&("part:b/c", "variant_missing")));
        // the loop is said once for each spec on it
        for s in ["asset:a", "asset:b", "asset:c"] {
            assert!(codes.contains(&(s, "nesting_loop")), "{s}: {codes:?}");
        }
    }

    #[test]
    fn a_piece_keeps_the_body_frame_and_names_real_bodies() {
        let piece = |id: &str, on: &str, at: &str| {
            let mut s = spec(id, &[], &[]);
            let text = format!(
                "[asset]\nid = \"{id}\"\nname = \"{id}\"\n[piece]\nslot = \"torso\"\non = [{on}]\n[[parts]]\nid = \"p\"\nwhat = \"p\"\nmaterial = \"iron\"\nat = [{at}]\n[parts.source]\nkind = \"asset\"\nfrom = \"x\"\n"
            );
            s.parts = parse(&text).unwrap().parts;
            s.piece = parse(&text).unwrap().piece;
            s
        };
        let cases = [
            ("[1.0, 0.0, 0.0]", "\"body\"", Some("piece_at"), None),
            // a turn also takes the piece out of the body's frame
            ("[0.0, 0.0, 0.0]]\nturn = [[0.0, 90.0, 0.0]", "\"body\"", Some("piece_at"), None),
            ("[0.0, 0.0, 0.0]", "\"ghost\"", None, Some("piece_on")),
            ("[0.0, 0.0, 0.0]", "\"body\"", None, None),
        ];
        for (at, on, want_at, want_on) in cases {
            let specs = vec![spec("body", &[], &[]), piece("jacket", on, at)];
            let mut cat = Catalog::default();
            check(&specs[1], &Default::default(), &mut cat);
            nesting(&specs, &mut cat);
            let has = |c: &str| cat.findings.iter().any(|f| f.code == c);
            assert_eq!(has("piece_at"), want_at.is_some(), "{at} {on}");
            assert_eq!(has("piece_on"), want_on.is_some(), "{at} {on}");
        }
    }

    #[test]
    fn an_asset_part_is_a_closed_box() {
        let text = "[asset]\nid = \"a\"\nname = \"A\"\n[[parts]]\nid = \"e\"\nwhat = \"motor\"\nmaterial = \"iron\"\n[parts.source]\nkind = \"asset\"\nfrom = \"engine\"\n";
        let mut cat = Catalog::default();
        check(&parse(text).unwrap(), &Default::default(), &mut cat);
        let codes: Vec<&str> = cat.findings.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"closed_box"), "{codes:?}");
        assert!(!codes.contains(&"material_unset") && !codes.contains(&"source_kind"));
    }
}

#[cfg(test)]
mod anchor_tests {
    use super::*;

    const HEAD: &str = "[asset]\nid = \"a\"\nname = \"A\"\n[[parts]]\nid = \"p\"\nwhat = \"p\"\nmaterial = \"oak\"\n[parts.source]\nkind = \"search\"\nquery = \"q\"\n";

    fn codes(anchors: &str) -> Vec<String> {
        let mut cat = Catalog::default();
        check(&parse(&format!("{HEAD}{anchors}")).unwrap(), &Default::default(), &mut cat);
        cat.findings.into_iter().map(|f| f.code).collect()
    }

    #[test]
    fn reads_anchors_with_defaults() {
        let s = parse(&format!(
            "{HEAD}[[anchors]]\nid = \"top\"\nclass = \"socket\"\nat = [0.0, 1.5, 0.0]\nturn = [0.0, 90.0, 0.0]\n[[anchors]]\nid = \"base\"\nclass = \"floor\"\n"
        ))
        .unwrap();
        assert_eq!(s.anchors.len(), 2);
        assert_eq!(s.anchors[0].class, "socket");
        assert_eq!(s.anchors[0].at, [0.0, 1.5, 0.0]);
        assert_eq!(s.anchors[0].turn, [0.0, 90.0, 0.0]);
        assert_eq!(s.anchors[1].at, [0.0; 3]);
        assert_eq!(s.anchors[1].turn, [0.0; 3]);
    }

    #[test]
    fn a_spec_without_anchors_serializes_as_before() {
        let out = toml::to_string(&parse(HEAD).unwrap()).unwrap();
        assert!(!out.contains("anchors"), "{out}");
    }

    #[test]
    fn flags_a_bad_anchor_id() {
        let c = codes("[[anchors]]\nid = \"top one\"\nclass = \"socket\"\n");
        assert!(c.contains(&"anchor_id".to_string()), "{c:?}");
    }

    #[test]
    fn flags_a_repeated_anchor_id() {
        let c = codes("[[anchors]]\nid = \"top\"\nclass = \"s\"\n[[anchors]]\nid = \"top\"\nclass = \"s\"\n");
        assert!(c.contains(&"anchor_repeated".to_string()), "{c:?}");
        assert!(!c.contains(&"anchor_id".to_string()), "{c:?}");
    }

    #[test]
    fn a_clean_spec_has_neither() {
        let c = codes("[[anchors]]\nid = \"top\"\nclass = \"s\"\n[[anchors]]\nid = \"base\"\nclass = \"s\"\n");
        assert!(!c.iter().any(|x| x.starts_with("anchor_")), "{c:?}");
    }

    #[test]
    fn reads_a_piece_and_an_anchor_bone() {
        let s = parse(&format!(
            "{HEAD}[piece]\nslot = \"head\"\non = [\"body_a\"]\nhides = [\"hair\"]\nbone = \"head\"\n[[anchors]]\nid = \"hat\"\nclass = \"socket\"\nbone = \"head\"\n"
        ))
        .unwrap();
        let p = s.piece.unwrap();
        assert_eq!(p.slot, "head");
        assert_eq!(p.on, ["body_a"]);
        assert_eq!(p.hides, ["hair"]);
        assert_eq!(p.bone.as_deref(), Some("head"));
        assert_eq!(s.anchors[0].bone.as_deref(), Some("head"));
    }

    #[test]
    fn an_unknown_piece_field_is_refused() {
        let r = parse(&format!(
            "{HEAD}[piece]\nslot = \"head\"\ncompatible_with = [\"x\"]\n"
        ));
        assert!(r.is_err(), "{r:?}");
    }

    #[test]
    fn no_piece_and_no_bone_serialize_as_before() {
        let out = toml::to_string(
            &parse(&format!("{HEAD}[[anchors]]\nid = \"a\"\nclass = \"s\"\n")).unwrap(),
        )
        .unwrap();
        assert!(!out.contains("piece") && !out.contains("bone"), "{out}");
    }
}

#[cfg(test)]
mod mesh_tests {
    use super::*;

    const HEAD: &str = "[asset]\nid = \"a\"\nname = \"A\"\n[[parts]]\nid = \"p\"\nwhat = \"p\"\nmaterial = \"oak\"\n[parts.source]\nkind = \"search\"\nquery = \"q\"\n";
    const RECIPE: &str = "[asset]\nid = \"a\"\nname = \"A\"\n[generator]\nmaterial = \"oak\"\n[[generator.ops]]\nop = \"sphere\"\n";

    #[test]
    fn an_existing_spec_has_no_mesh_rules() {
        let s = parse(include_str!("../../../examples/specs/hoist.toml")).unwrap();
        assert!(s.mesh.is_none());
        let out = toml::to_string(&s).unwrap();
        assert!(!out.contains("mesh"), "{out}");
    }

    #[test]
    fn mesh_rules_are_checked() {
        let read = parse(&format!("{HEAD}[mesh]\ngenus = 1\nnormals = \"inward\"\n")).unwrap();
        let m = read.mesh.unwrap();
        assert_eq!((m.components, m.genus, m.normals), (1, 1, Normals::Inward));
        assert_eq!(parse(&format!("{HEAD}[mesh]\n")).unwrap().mesh.unwrap().normals, Normals::Outward);
        // (text, readable, codes expected from spec::check)
        let cases: [(String, bool, &[&str]); 5] = [
            (format!("{HEAD}[mesh]\ngenius = 1\n"), false, &[]),
            (format!("{HEAD}[mesh]\nnormals = \"up\"\n"), false, &[]),
            (format!("{HEAD}[mesh]\ncomponents = 0\n"), true, &["mesh_components"]),
            (format!("{RECIPE}[mesh]\n"), true, &["mesh_on_generator"]),
            (format!("{HEAD}[mesh]\ncomponents = 2\ngenus = 3\n"), true, &[]),
        ];
        for (text, readable, want) in cases {
            let Ok(s) = parse(&text) else {
                assert!(!readable, "should read: {text}");
                continue;
            };
            assert!(readable, "should not read: {text}");
            let mut cat = Catalog::default();
            check(&s, &Default::default(), &mut cat);
            let got: Vec<&str> = cat.findings.iter().map(|f| f.code.as_str()).filter(|c| c.starts_with("mesh_")).collect();
            assert_eq!(got, want, "{text}");
        }
    }
}
