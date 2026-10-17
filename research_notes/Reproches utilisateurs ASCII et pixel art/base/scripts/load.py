"""Load, validate and normalise the complaint lines (step 1 of the consolidation)."""
import json
import re
import unicodedata
from pathlib import Path

ROOT = Path(r"C:\Users\micka\Desktop\Asciitect")
RESEARCH = ROOT / "research_notes" / "Reproches utilisateurs ASCII et pixel art"
BASE = RESEARCH / "base"

ORIGINS = [
    "aseprite_officiel", "aseprite_communaute", "pixel_bureau_autres", "pixel_web_tablette",
    "ascii_bureau", "ascii_web_animation", "animation_export",
]
AUDIT_ORIGIN = "audit-2026-10-10"

FIELDS = ["outil", "famille", "theme", "sous_theme", "reproche", "citation", "source_url",
          "source_type", "date", "poids", "statut", "frequence", "provenance", "transposable", "note"]

ALLOWED = {
    "famille": ["pixel-bureau", "pixel-web", "pixel-tablette", "ascii-bureau", "ascii-web",
                "ascii-terminal", "transversal"],
    "theme": ["animation-timeline", "export", "import", "calques", "couleur-palette", "outils-dessin",
              "selection-transformation", "typo-glyphes-caracteres", "fidelite-texte",
              "interface-ergonomie", "raccourcis-entrees", "accessibilite", "stabilite-performance",
              "perte-de-donnees", "fichiers-formats-projet", "plateforme-installation",
              "documentation-aide", "decouverte-apprentissage", "collaboration-partage",
              "extensibilite-scripts", "maintenance-projet", "prix-licence", "autre"],
    "source_type": ["github-issue", "forum-officiel", "steam", "reddit", "hn", "app-store", "itch",
                    "blog", "autre"],
    "statut": ["ouvert", "corrigé", "contourné", "refusé-par-l-auteur", "inconnu"],
    "frequence": ["unique", "récurrent", "très-fréquent"],
    "provenance": ["brut", "résumé", "archive", "extrait-recherche"],
    "transposable": ["oui", "partiel", "non"],
}

# Same tool written two ways across files: one spelling kept (meaning unchanged).
TOOL_ALIASES = {
    "Ascii-Motion": "ASCII Motion",
    "agg (asciinema gif generator)": "agg",
}

MONTHS = {m: i + 1 for i, m in enumerate(
    ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"])}


def _fold(s):
    s = unicodedata.normalize("NFKD", str(s)).encode("ascii", "ignore").decode().lower()
    return re.sub(r"[^a-z0-9]+", "-", s).strip("-")


def map_value(field, value, log, rid):
    """Return an allowed value; map near-misses, never invent a new value."""
    allowed = ALLOWED[field]
    if value in allowed:
        return value
    folded = {_fold(a): a for a in allowed}
    key = _fold(value)
    synonyms = {"refuse": "refusé-par-l-auteur", "refuse-par-l-auteur": "refusé-par-l-auteur",
                "wontfix": "refusé-par-l-auteur", "frequent": "récurrent", "tres-frequent": "très-fréquent",
                "summary": "résumé", "raw": "brut", "snippet": "extrait-recherche", "yes": "oui",
                "no": "non", "partial": "partiel", "github": "github-issue", "forum": "forum-officiel"}
    new = folded.get(key) or synonyms.get(key)
    if new is None:
        log.append(f"{rid} : valeur hors liste {field}={value!r} sans correspondance, laissée telle quelle")
        return value
    log.append(f"{rid} : {field} {value!r} -> {new!r}")
    return new


def normalise_date(d, log, rid):
    d = (d or "").strip()
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}|\d{4}-\d{2}", d):
        return d
    if d == "":
        log.append(f"{rid} : date vide (inconnue dans la source), laissée vide")
        return d
    if re.fullmatch(r"\d{4}", d):
        log.append(f"{rid} : date à l'année seule ({d}), gardée telle quelle (mois inconnu)")
        return d
    m = re.fullmatch(r"(\d{4})[/.](\d{1,2})(?:[/.](\d{1,2}))?", d)
    if m:
        new = f"{m[1]}-{int(m[2]):02d}" + (f"-{int(m[3]):02d}" if m[3] else "")
    else:
        m = re.fullmatch(r"(\d{1,2})[/.](\d{1,2})[/.](\d{4})", d)
        if m:
            new = f"{m[3]}-{int(m[2]):02d}-{int(m[1]):02d}"
        else:
            m = re.match(r"(\d{4})-(\d{2})-(\d{2})T", d)
            new = f"{m[1]}-{m[2]}-{m[3]}" if m else None
    if new is None:
        log.append(f"{rid} : date {d!r} non reconnue, laissée telle quelle")
        return d
    log.append(f"{rid} : date {d!r} -> {new!r}")
    return new


def load_all():
    """Return (records, log). Each record gets id, origine; ids follow origin then line order."""
    from audit_lines import LINES as AUDIT
    log = []
    raw = []
    for origin in ORIGINS:
        path = BASE / f"{origin}.jsonl"
        data = path.read_bytes()
        if data.startswith(b"\xef\xbb\xbf"):
            log.append(f"{origin}.jsonl : BOM présent, ignoré à la lecture")
        for n, line in enumerate(data.decode("utf-8-sig").splitlines(), 1):
            if not line.strip():
                log.append(f"{origin}.jsonl ligne {n} : ligne vide ignorée")
                continue
            try:
                obj = json.loads(line)
            except json.JSONDecodeError as e:
                log.append(f"{origin}.jsonl ligne {n} : JSON invalide ({e}), ligne non chargée")
                continue
            raw.append((origin, n, obj))
    for n, obj in enumerate(AUDIT, 1):
        raw.append((AUDIT_ORIGIN, n, dict(obj)))

    records = []
    for i, (origin, n, obj) in enumerate(raw, 1):
        rid = f"R{i:04d}"
        missing = [f for f in FIELDS if f not in obj]
        extra = [f for f in obj if f not in FIELDS]
        if missing:
            log.append(f"{rid} ({origin} l.{n}) : champs absents {missing}, mis à vide")
        if extra:
            log.append(f"{rid} ({origin} l.{n}) : champs en trop {extra}, versés dans la note")
        rec = {"id": rid, "origine": origin}
        for f in FIELDS:
            v = obj.get(f, "")
            rec[f] = "" if v is None else str(v).strip() if not isinstance(v, str) else v.strip()
        for f in extra:
            rec["note"] = (rec["note"] + f" [{f} : {obj[f]}]").strip()
        for f in ALLOWED:
            rec[f] = map_value(f, rec[f], log, rid)
        rec["date"] = normalise_date(rec["date"], log, rid)
        if rec["outil"] in TOOL_ALIASES:
            new = TOOL_ALIASES[rec["outil"]]
            log.append(f"{rid} : outil {rec['outil']!r} -> {new!r} (même outil, graphie unifiée)")
            rec["outil"] = new
        nwords = len(rec["citation"].split())
        if nwords > 15:
            log.append(f"{rid} : citation de {nwords} mots (> 15), laissée telle quelle")
        if not rec["reproche"]:
            log.append(f"{rid} : reproche vide")
        rec["_line"] = n
        records.append(rec)
    return records, log
