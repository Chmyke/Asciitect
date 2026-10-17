"""Consolidate the user-complaint database (ASCII and pixel-art editors).

Run:  python -X utf8 build.py
Steps: load + validate (load.py) -> drop true duplicates (duplicates.py) -> assign grappes
(grappes/g_*.py, then grappes/merges.py) -> write jsonl, csv, xlsx, grappes.md -> verify.
"""
import collections
import csv
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE / "grappes"))

from load import load_all, RESEARCH, BASE, ROOT, FIELDS, ALLOWED, ORIGINS, AUDIT_ORIGIN  # noqa: E402
from duplicates import DUPLICATES  # noqa: E402
from merges import resolve  # noqa: E402

REPORTS = ROOT / "reports"
OUT_JSONL = BASE / "base_complete.jsonl"
OUT_CSV = REPORTS / "Reproches utilisateurs ASCII et pixel art base.csv"
OUT_XLSX = REPORTS / "Reproches utilisateurs ASCII et pixel art base.xlsx"
OUT_MD = RESEARCH / "grappes.md"

OUT_FIELDS = ["id", "origine"] + FIELDS + ["grappe", "nb_outils_grappe", "nb_lignes_grappe"]
HEADERS_FR = {
    "id": "Identifiant", "origine": "Origine", "outil": "Outil", "famille": "Famille",
    "theme": "Thème", "sous_theme": "Sous-thème", "reproche": "Reproche", "citation": "Citation",
    "source_url": "URL de la source", "source_type": "Type de source", "date": "Date",
    "poids": "Poids", "statut": "Statut", "frequence": "Fréquence", "provenance": "Provenance",
    "transposable": "Transposable", "note": "Note", "grappe": "Grappe",
    "nb_outils_grappe": "Nb d'outils (grappe)", "nb_lignes_grappe": "Nb de lignes (grappe)",
}


# ---------------------------------------------------------------- grappes
def load_grappe_map():
    """Return {id: grappe label} after the merge pass; fail on gaps or double assignment."""
    assign = {}
    for path in sorted((HERE / "grappes").glob("g_*.py")):
        spec = importlib.util.spec_from_file_location(path.stem, path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        for label, ids in mod.G.items():
            final = resolve(label)
            for rid in ids.split():
                if rid in assign:
                    raise SystemExit(f"{rid} assigné deux fois ({assign[rid]!r} et {final!r})")
                assign[rid] = final
    return assign


# ---------------------------------------------------------------- dedup
def drop_duplicates(records):
    by_id = {r["id"]: r for r in records}
    dropped = []
    for dup_id, keep_id in DUPLICATES.items():
        dup, keep = by_id[dup_id], by_id[keep_id]
        if dup["source_url"].rstrip("/") != keep["source_url"].rstrip("/"):
            raise SystemExit(f"{dup_id}/{keep_id} : URL différentes, pas un vrai doublon")
        extra = f"Doublon fusionné {dup_id} ({dup['origine']}) : « {dup['reproche']} »"
        if dup["citation"] and dup["citation"] != keep["citation"]:
            extra += f" ; citation : « {dup['citation']} »"
        if dup["note"]:
            extra += f" ; note : {dup['note']}"
        if dup["poids"] and dup["poids"] != keep["poids"]:
            extra += f" ; poids : {dup['poids']}"
        keep["note"] = (keep["note"] + " | " + extra) if keep["note"] else extra
        if not keep["citation"] and dup["citation"]:
            keep["citation"] = dup["citation"]
        dropped.append((dup_id, keep_id, dup["origine"], keep["origine"], dup["source_url"]))
    kept = [r for r in records if r["id"] not in DUPLICATES]
    return kept, dropped


def add_grappes(records, assign):
    missing = [r["id"] for r in records if r["id"] not in assign]
    unknown = [i for i in assign if i not in {r["id"] for r in records}]
    if missing or unknown:
        raise SystemExit(f"sans grappe : {missing} ; ids inconnus : {unknown}")
    for r in records:
        r["grappe"] = assign[r["id"]]
    groups = collections.defaultdict(list)
    for r in records:
        groups[r["grappe"]].append(r)
    for r in records:
        g = groups[r["grappe"]]
        r["nb_outils_grappe"] = len({x["outil"] for x in g})
        r["nb_lignes_grappe"] = len(g)
    return groups


# ---------------------------------------------------------------- helpers
def pct(n, d):
    return f"{100 * n / d:.0f} %" if d else "0 %"


def dominant_theme(lines):
    c = collections.Counter(x["theme"] for x in lines)
    return sorted(c.items(), key=lambda kv: (-kv[1], kv[0]))[0][0]


def precision_score(r):
    """Prefer lines that carry a verbatim quote, raw provenance, a precise and long wording."""
    s = len(r["reproche"])
    s += 60 if r["citation"] else 0
    s += 30 if r["provenance"] in ("brut", "archive") else 0
    s += 20 if r["transposable"] == "oui" else 0
    return s


def best_examples(lines, n=3):
    picked, tools = [], set()
    for r in sorted(lines, key=precision_score, reverse=True):
        if r["outil"] in tools and len({x["outil"] for x in lines}) > len(tools):
            continue
        picked.append(r)
        tools.add(r["outil"])
        if len(picked) == n:
            break
    if len(picked) < min(n, len(lines)):
        for r in sorted(lines, key=precision_score, reverse=True):
            if r not in picked:
                picked.append(r)
            if len(picked) == min(n, len(lines)):
                break
    return picked


def grappe_rows(groups):
    rows = []
    for label, lines in groups.items():
        tools = collections.Counter(x["outil"] for x in lines)
        fams = collections.Counter(x["famille"] for x in lines)
        oui = sum(x["transposable"] == "oui" for x in lines)
        rows.append({
            "grappe": label, "theme": dominant_theme(lines), "nb_lignes": len(lines),
            "nb_outils": len(tools),
            "outils": ", ".join(t for t, _ in tools.most_common()),
            "familles": ", ".join(f for f, _ in fams.most_common()),
            "oui": oui, "part_oui": oui / len(lines),
            "exemple": best_examples(lines, 1)[0],
            "ids": " ".join(x["id"] for x in sorted(lines, key=lambda x: x["id"])),
            "lines": lines,
        })
    rows.sort(key=lambda g: (-g["nb_outils"], -g["nb_lignes"], g["grappe"].lower()))
    return rows


# ---------------------------------------------------------------- writers
def write_jsonl(records):
    with OUT_JSONL.open("w", encoding="utf-8", newline="\n") as f:
        for r in records:
            f.write(json.dumps({k: r[k] for k in OUT_FIELDS}, ensure_ascii=False) + "\n")


def write_csv(records):
    with OUT_CSV.open("w", encoding="utf-8-sig", newline="") as f:
        w = csv.writer(f, delimiter=";", quoting=csv.QUOTE_MINIMAL, lineterminator="\r\n")
        w.writerow([HEADERS_FR[k] for k in OUT_FIELDS])
        for r in records:
            w.writerow([r[k] for k in OUT_FIELDS])


LEGEND_FIELDS = [
    ("Identifiant", "R0001… : ordre stable, par origine (ordre ci-dessous) puis ordre des lignes du fichier d'origine. Les numéros des doublons retirés manquent (liste en annexe de grappes.md)."),
    ("Origine", "Fichier source de la ligne (base/<origine>.jsonl) ou « audit-2026-10-10 » pour les lignes tirées de l'audit du 10 octobre."),
    ("Outil", "Logiciel visé. « plusieurs » = remarque qui vaut pour plusieurs outils. Graphies unifiées : « Ascii-Motion » → « ASCII Motion », « agg (asciinema gif generator) » → « agg »."),
    ("Famille", "pixel-bureau, pixel-web, pixel-tablette : éditeurs de pixel art ; ascii-bureau, ascii-web, ascii-terminal : éditeurs ASCII/ANSI ; transversal : plateforme, format ou remarque générale."),
    ("Thème", "Domaine du reproche (liste fermée de 23 valeurs, voir ci-dessous)."),
    ("Sous-thème", "Précision libre écrite par le chercheur."),
    ("Reproche", "Le problème, reformulé en français sans changer le sens."),
    ("Citation", "Extrait verbatim de 15 mots au plus, dans la langue d'origine. Vide si la source n'en donnait pas."),
    ("URL de la source", "Lien vers le message, le ticket ou l'avis."),
    ("Type de source", "github-issue, forum-officiel, steam, reddit, hn (Hacker News), app-store, itch, blog, autre."),
    ("Date", "AAAA-MM-JJ, AAAA-MM, ou AAAA seule quand la source ne donne que l'année ; vide si inconnue."),
    ("Poids", "Signal d'audience quand il existe (👍, commentaires, votes « utile », vues). Texte libre."),
    ("Statut", "ouvert, corrigé, contourné, refusé-par-l-auteur, inconnu."),
    ("Fréquence", "unique (une personne ou un fil), récurrent (2 à 4 mentions indépendantes), très-fréquent (5 et plus, ou thème dominant)."),
    ("Provenance", "brut (texte lu tel quel par API), résumé (passé par un outil qui résume : citation à revérifier), archive (lu via une archive : Wayback, PullPush), extrait-recherche (extrait de résultat de recherche, parfois tronqué)."),
    ("Transposable", "oui / partiel / non : le reproche vaut-il pour Asciitect, éditeur d'art ASCII avec animation à la Aseprite ?"),
    ("Note", "Contexte, réponse de l'équipe, et texte des doublons fusionnés."),
    ("Grappe", "Libellé court du besoin sous-jacent, commun à toutes les lignes qui expriment le même besoin, quels que soient l'outil et le thème."),
    ("Nb d'outils (grappe)", "Nombre d'outils distincts dans la grappe."),
    ("Nb de lignes (grappe)", "Nombre de lignes de la grappe."),
]

ORIGIN_NOTES = {
    "aseprite_officiel": "GitHub d'Aseprite (API) et forum community.aseprite.org (API Discourse), plus notes de version. Trous : ~85 issues lues en détail sur 6 000+ ; doublons GitHub non exploités ; votes Discourse non exposés ; catégorie Scripts non lue. Biais : peu de 👍 en valeur absolue (101 au plus) ; les vues du forum mesurent surtout ce que cherchent les débutants.",
    "aseprite_communaute": "Avis Steam (292 négatifs lus, positifs anglais avec « mais »), commentaires Reddit via l'archive PullPush, HN, quelques blogs. Trous : PullPush a refusé les fils complets (HTTP 429) ; discussions Steam lues au titre seulement ; avis positifs non anglais non lus. Biais : Steam domine (174 lignes sur 231).",
    "pixel_bureau_autres": "Pixelorama, LibreSprite, Pyxel Edit, GraphicsGale, Pro Motion, GrafX2, Krita, GIMP, Photoshop, PixiEditor, etc. Trous : tickets GitLab de GrafX2 non listables (seule la liste de diffusion lue) ; lignes Photoshop et GrafX2 passées par un outil de résumé.",
    "pixel_web_tablette": "Piskel, Lospec, Pixilart, JS Paint, Photopea et applications tablette (Pixquare, Resprite, Pixaki, Procreate…). Trous : Play Store, forums Discord et Procreate Folk non lus ; avis App Store limités aux récents par pays ; corps de tickets lus jusqu'à 260 caractères.",
    "ascii_bureau": "Éditeurs ASCII/ANSI/PETSCII installés (Moebius et forks, PabloDraw, Icy Draw, Durdraw, Ascii Draw, Petmate, REXPaint, Playscii…). Complète l'audit du 10 octobre sans reprendre ses URL. Trous : forum Grid Sage fermé (lu via Wayback) ; itch.io bloqué (lu via Wayback).",
    "ascii_web_animation": "Éditeurs ASCII web et outils d'animation texte (asciiflow, MonoSketch, ASCII Motion, ascii.rest…), HN. Exclut ce que l'audit du 10 octobre citait déjà. Trou principal : Reddit illisible (PullPush refuse les agents, reddit.com renvoie 403).",
    "animation_export": "Animation et export (GIF, vidéo, planches) tous outils confondus, plateformes de partage (Discord, X, Mastodon, Bluesky). Recoupe en partie les autres fichiers (47 doublons retirés). Trous : citations du forum Aseprite tirées d'extraits de recherche ; aucune source primaire sur le réencodage des GIF par Discord, Reddit ou Slack.",
    AUDIT_ORIGIN: "Converti par ce script depuis les notes anglaises de l'audit (Audit concurrentiel éditeurs ASCII/retours_utilisateurs.md, non modifié). Seuls les reproches et souhaits cités sont repris (pas les éloges ni les chiffres d'adoption). Les tickets GitHub sans étiquette de provenance sont notés « brut » (l'audit dit les avoir lus par API) ; quelques liens pointent vers un fil faute de lien de commentaire ; certaines dates manquent dans l'audit.",
}


def write_xlsx(records, rows):
    from openpyxl import Workbook
    from openpyxl.styles import Alignment, Font, PatternFill
    from openpyxl.utils import get_column_letter
    from openpyxl.cell.cell import ILLEGAL_CHARACTERS_RE

    def clean(v):
        return ILLEGAL_CHARACTERS_RE.sub("", v) if isinstance(v, str) else v

    bold = Font(bold=True)
    head_fill = PatternFill("solid", fgColor="DDE4EE")
    wrap = Alignment(wrap_text=True, vertical="top")
    top = Alignment(vertical="top")
    wb = Workbook()

    ws = wb.active
    ws.title = "Retours"
    ws.append([HEADERS_FR[k] for k in OUT_FIELDS])
    for r in records:
        ws.append([clean(r[k]) for k in OUT_FIELDS])
    widths = {"id": 9, "origine": 18, "outil": 20, "famille": 14, "theme": 22, "sous_theme": 28,
              "reproche": 70, "citation": 40, "source_url": 40, "source_type": 14, "date": 11,
              "poids": 16, "statut": 14, "frequence": 13, "provenance": 16, "transposable": 12,
              "note": 50, "grappe": 45, "nb_outils_grappe": 10, "nb_lignes_grappe": 10}
    for i, k in enumerate(OUT_FIELDS, 1):
        ws.column_dimensions[get_column_letter(i)].width = widths[k]
    for c in ws[1]:
        c.font, c.fill, c.alignment = bold, head_fill, wrap
    rep_col = OUT_FIELDS.index("reproche") + 1
    for row in ws.iter_rows(min_row=2):
        for c in row:
            c.alignment = wrap if c.column == rep_col else top
    ws.freeze_panes = "A2"
    ws.auto_filter.ref = ws.dimensions

    wg = wb.create_sheet("Grappes")
    hg = ["Grappe", "Thème dominant", "Nb de lignes", "Nb d'outils", "Outils", "Familles",
          "Part transposable « oui »", "Exemple de reproche", "Identifiants"]
    wg.append(hg)
    for g in rows:
        ex = g["exemple"]
        wg.append([g["grappe"], g["theme"], g["nb_lignes"], g["nb_outils"], g["outils"],
                   g["familles"], round(g["part_oui"], 3), clean(f"{ex['reproche']} ({ex['id']}, {ex['outil']})"),
                   g["ids"]])
    for i, w in enumerate([45, 22, 10, 10, 40, 28, 12, 70, 40], 1):
        wg.column_dimensions[get_column_letter(i)].width = w
    for c in wg[1]:
        c.font, c.fill, c.alignment = bold, head_fill, wrap
    for row in wg.iter_rows(min_row=2):
        for c in row:
            c.alignment = wrap if c.column in (5, 8, 9) else top
        row[6].number_format = "0%"
    wg.freeze_panes = "A2"
    wg.auto_filter.ref = wg.dimensions

    wo = wb.create_sheet("Par outil")
    themes = ALLOWED["theme"]
    count = collections.Counter((r["outil"], r["theme"]) for r in records)
    per_tool = collections.Counter(r["outil"] for r in records)
    fam = {}
    for r in records:
        fam.setdefault(r["outil"], collections.Counter())[r["famille"]] += 1
    wo.append(["Outil", "Famille", "Total"] + themes)
    for tool, total in sorted(per_tool.items(), key=lambda kv: (-kv[1], kv[0].lower())):
        wo.append([tool, fam[tool].most_common(1)[0][0], total] + [count[(tool, t)] or None for t in themes])
    wo.append(["Total", "", len(records)] + [sum(count[(t2, t)] for t2 in per_tool) for t in themes])
    wo.column_dimensions["A"].width = 34
    wo.column_dimensions["B"].width = 14
    for i in range(3, len(themes) + 4):
        wo.column_dimensions[get_column_letter(i)].width = 11
    for c in wo[1]:
        c.font, c.fill = bold, head_fill
        c.alignment = Alignment(wrap_text=True, vertical="bottom", text_rotation=0)
    wo.row_dimensions[1].height = 45
    for c in wo[wo.max_row]:
        c.font = bold
    wo.freeze_panes = "D2"
    wo.auto_filter.ref = f"A1:{get_column_letter(len(themes) + 3)}{wo.max_row - 1}"

    wl = wb.create_sheet("Légende")
    wl.append(["Champ ou valeur", "Signification"])
    for k, v in LEGEND_FIELDS:
        wl.append([k, v])
    wl.append([])
    wl.append(["Thèmes (liste fermée)", ", ".join(themes)])
    wl.append([])
    wl.append(["Origine", "Contenu, trous et biais connus"])
    origin_count = collections.Counter(r["origine"] for r in records)
    for o in ORIGINS + [AUDIT_ORIGIN]:
        wl.append([f"{o} ({origin_count[o]} lignes)", ORIGIN_NOTES[o]])
    wl.append([])
    wl.append(["Biais généraux", BIASES_TEXT])
    wl.column_dimensions["A"].width = 34
    wl.column_dimensions["B"].width = 120
    for row in wl.iter_rows():
        for c in row:
            c.alignment = wrap
        if row[0].value in ("Champ ou valeur", "Origine"):
            for c in row:
                c.font, c.fill = bold, head_fill
    wb.save(OUT_XLSX)


BIASES_TEXT = (
    "Reddit en grande partie inaccessible (PullPush a refusé les agents, reddit.com renvoie 403) : les lignes Reddit "
    "viennent d'extraits d'archive sans contexte de fil. Les 👍 GitHub sont un signal faible (peu de votants, le "
    "tri par commentaires est dominé par la compilation). Steam domine les lignes Aseprite hors tracker. Les vues du "
    "forum Aseprite reflètent surtout les recherches de débutants. Aseprite pèse plus du tiers de la base : les "
    "comptes par thème mesurent l'effort de collecte autant que la gravité des problèmes."
)


def write_md(records, rows, dropped, log):
    n = len(records)
    L = []
    a = L.append
    a("# Grappes de reproches : éditeurs ASCII et pixel art")
    a("")
    a(f"État au 2026-10-17. {n} lignes, {len(rows)} grappes. Base complète : `base/base_complete.jsonl` ; "
      "tableur : `reports/Reproches utilisateurs ASCII et pixel art base.xlsx` (et `.csv`). "
      "Produit par un script Python (consolidation des 7 fichiers `base/*.jsonl` et de l'audit du 2026-10-10).")
    a("")
    a("Une **grappe** réunit les lignes qui expriment le même besoin, quel que soit l'outil. "
      "Le classement suit le nombre d'outils distincts, puis le nombre de lignes : un besoin cité "
      "dans beaucoup d'outils compte plus qu'un besoin répété dans un seul.")
    a("")
    a("## Statistiques")
    a("")

    def table(title, counter, total, limit=None):
        a(f"**{title}**")
        a("")
        a("| Valeur | Lignes | Part |")
        a("|---|---:|---:|")
        items = sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0]).lower()))
        for k, v in items[:limit] if limit else items:
            a(f"| {k} | {v} | {pct(v, total)} |")
        a("")

    oc = collections.Counter(r["origine"] for r in records)
    a("**Lignes par origine**")
    a("")
    a("| Origine | Lignes | Part |")
    a("|---|---:|---:|")
    for o in ORIGINS + [AUDIT_ORIGIN]:
        a(f"| {o} | {oc[o]} | {pct(oc[o], n)} |")
    a("")
    table("Lignes par famille", collections.Counter(r["famille"] for r in records), n)
    table("Lignes par thème", collections.Counter(r["theme"] for r in records), n)
    table("Lignes par outil (30 premiers)", collections.Counter(r["outil"] for r in records), n, 30)
    table("Transposable à Asciitect", collections.Counter(r["transposable"] for r in records), n)
    table("Provenance", collections.Counter(r["provenance"] for r in records), n)
    a("**Biais connus**")
    a("")
    a("- Reddit est en grande partie inaccessible : PullPush a refusé les agents (HTTP 429, « pas de collecte gratuite "
      "pour les agents ») et reddit.com renvoie 403. Les lignes Reddit sont des extraits d'archive, sans le contexte des fils.")
    a("- Les réactions GitHub sont un signal faible : l'issue Aseprite la plus votée a 101 👍, et le tri par commentaires "
      "est dominé par les problèmes de compilation.")
    a("- Steam domine les lignes Aseprite hors tracker (174 des 231 lignes de `aseprite_communaute`).")
    a("- Les vues du forum Aseprite mesurent surtout ce que les débutants cherchent sur un moteur de recherche (fils « top » de 2017-2022).")
    a("- Aseprite pèse à lui seul plus du tiers de la base : un thème très fourni peut refléter l'effort de collecte autant que la gravité.")
    a("- Les lignes « résumé » et « extrait-recherche » ont des citations à revérifier avant de les reprendre mot pour mot.")
    a("")
    a("## Toutes les grappes")
    a("")
    a("Pour chaque grappe : thème dominant, nombre de lignes et d'outils, outils, familles, part transposable « oui », "
      "puis les reproches les plus précis avec leur identifiant.")
    a("")
    for g in rows:
        a(f"### {g['grappe']}")
        a("")
        a(f"Thème : {g['theme']} · {g['nb_lignes']} ligne{'s' if g['nb_lignes'] > 1 else ''} · "
          f"{g['nb_outils']} outil{'s' if g['nb_outils'] > 1 else ''} · transposable « oui » : {pct(g['oui'], g['nb_lignes'])}")
        a("")
        a(f"Outils : {g['outils']}. Familles : {g['familles']}.")
        a("")
        for r in best_examples(g["lines"], 3):
            cit = f" — « {r['citation']} »" if r["citation"] else ""
            a(f"- **{r['id']}** ({r['outil']}, {r['date'] or 'date inconnue'}) : {r['reproche']}{cit}")
        a("")
    a("## Points rares ou uniques")
    a("")
    a("Grappes d'une seule ligne, précises et transposables à Asciitect (« oui »). "
      "Un point isolé n'est pas un point faible : c'est souvent un cas limite qu'un concurrent a raté.")
    a("")
    singles = [g for g in rows if g["nb_lignes"] == 1 and g["lines"][0]["transposable"] == "oui"]
    for g in sorted(singles, key=lambda g: g["grappe"].lower()):
        r = g["lines"][0]
        a(f"- **{g['grappe']}** — {r['id']} ({r['outil']}, {r['theme']}) : {r['reproche']}")
    if not singles:
        a("- (aucune)")
    others = [g for g in rows if g["nb_lignes"] == 1 and g["lines"][0]["transposable"] != "oui"]
    if others:
        a("")
        a("Grappes d'une ligne non retenues ici (transposable « partiel » ou « non ») : "
          + ", ".join(f"{g['grappe']} ({g['lines'][0]['id']})" for g in others) + ".")
    a("")
    a("## Annexe A : doublons retirés")
    a("")
    a("Règle : même URL de source **et** même reproche. Le même reproche venu d'une autre source est gardé "
      "(c'est une preuve de fréquence). Chaque doublon a été vérifié à la lecture ; son texte, sa citation et sa note "
      "sont recopiés dans la note de la ligne gardée.")
    a("")
    a("| Retiré | Gardé | Origine retirée | Origine gardée | Source |")
    a("|---|---|---|---|---|")
    for d, k, od, ok, url in dropped:
        a(f"| {d} | {k} | {od} | {ok} | {url} |")
    a("")
    a("Paire examinée mais gardée : R1420 et R1421 (même fil HN 45037904, mais l'une demande Windows, l'autre Linux).")
    a("")
    a("## Annexe B : contrôle des valeurs")
    a("")
    a("Chaque ligne a été relue : JSON valide, 15 champs présents, valeurs des listes fermées "
      "(famille, thème, type de source, statut, fréquence, provenance, transposable) toutes dans la liste. "
      "Aucune valeur hors liste n'a dû être corrigée. Corrections et signalements :")
    a("")
    by_kind = collections.defaultdict(list)
    for msg in log:
        rid, _, text = msg.partition(" : ")
        if rid in DUPLICATES:
            continue  # the line is gone; its kept twin carries its text
        if text.startswith("date vide"):
            by_kind["Date vide (inconnue dans la source), laissée vide"].append(rid)
        elif text.startswith("date à l'année seule"):
            by_kind["Date à l'année seule, gardée (mois inconnu, pas inventé)"].append(rid)
        elif text.startswith("outil"):
            by_kind["Graphie de l'outil unifiée (Ascii-Motion → ASCII Motion ; agg (asciinema gif generator) → agg)"].append(rid)
        else:
            by_kind["Autre"].append(msg)
    for k, v in by_kind.items():
        a(f"- {k} : {len(v)} ligne{'s' if len(v) > 1 else ''} ({', '.join(v)}).")
    a("")
    OUT_MD.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")


# ---------------------------------------------------------------- verify
def verify(n_expected, n_grappes):
    from openpyxl import load_workbook
    problems = []
    jl = [json.loads(l) for l in OUT_JSONL.read_text(encoding="utf-8").splitlines()]
    raw_jsonl = OUT_JSONL.read_bytes()
    if raw_jsonl.startswith(b"\xef\xbb\xbf"):
        problems.append("jsonl : BOM présent")
    raw_csv = OUT_CSV.read_bytes()
    csv_bom = raw_csv[:3] == b"\xef\xbb\xbf"
    if not csv_bom:
        problems.append("csv : BOM absent")
    with OUT_CSV.open(encoding="utf-8-sig", newline="") as f:
        cr = list(csv.reader(f, delimiter=";"))
    csv_rows = cr[1:]
    if cr[0] != [HEADERS_FR[k] for k in OUT_FIELDS]:
        problems.append("csv : en-têtes inattendus")
    wb = load_workbook(OUT_XLSX, read_only=True)
    xr = list(wb["Retours"].iter_rows(values_only=True))[1:]
    xg = list(wb["Grappes"].iter_rows(values_only=True))[1:]
    counts = {"jsonl": len(jl), "csv": len(csv_rows), "xlsx": len(xr)}
    if len(set(counts.values())) != 1 or counts["jsonl"] != n_expected:
        problems.append(f"comptes différents : {counts} (attendu {n_expected})")
    ids = [o["id"] for o in jl]
    if len(ids) != len(set(ids)):
        problems.append("identifiants en double")
    if [row[0] for row in csv_rows] != ids or [row[0] for row in xr] != ids:
        problems.append("ordre des identifiants différent entre fichiers")
    if any(not o["grappe"] for o in jl):
        problems.append("ligne sans grappe")
    gcount = collections.Counter(o["grappe"] for o in jl)
    if len(gcount) != n_grappes or len(xg) != n_grappes:
        problems.append(f"nombre de grappes incohérent : jsonl {len(gcount)}, xlsx {len(xg)}, attendu {n_grappes}")
    if any(row[2] < 1 for row in xg) or sum(row[2] for row in xg) != n_expected:
        problems.append("feuille Grappes : grappe vide ou total faux")
    for o in jl:
        if o["nb_lignes_grappe"] != gcount[o["grappe"]]:
            problems.append(f"{o['id']} : nb_lignes_grappe faux")
            break
    for f, vals in ALLOWED.items():
        bad = [o["id"] for o in jl if o[f] not in vals]
        if bad:
            problems.append(f"{f} hors liste : {bad[:5]}")
    md = OUT_MD.read_text(encoding="utf-8")
    md_grappes = sum(1 for line in md.splitlines() if line.startswith("### "))
    if md_grappes != n_grappes:
        problems.append(f"grappes.md : {md_grappes} grappes au lieu de {n_grappes}")
    print(f"Vérification : jsonl {counts['jsonl']} · csv {counts['csv']} · xlsx {counts['xlsx']} lignes ; "
          f"{len(set(ids))} identifiants uniques ; {len(gcount)} grappes (xlsx {len(xg)}, md {md_grappes}) ; "
          f"CSV premiers octets {raw_csv[:3].hex(' ')} (BOM {'oui' if csv_bom else 'non'}) ; "
          f"feuilles xlsx : {', '.join(wb.sheetnames)}")
    wb.close()
    if problems:
        print("ÉCHEC :")
        for p in problems:
            print(" -", p)
        return 1
    print("Verdict : OK")
    return 0


def main():
    records, log = load_all()
    print(f"Chargé : {len(records)} lignes (base {sum(r['origine'] != AUDIT_ORIGIN for r in records)}, "
          f"audit {sum(r['origine'] == AUDIT_ORIGIN for r in records)})")
    records, dropped = drop_duplicates(records)
    print(f"Doublons retirés : {len(dropped)} ; lignes gardées : {len(records)}")
    groups = add_grappes(records, load_grappe_map())
    rows = grappe_rows(groups)
    print(f"Grappes : {len(rows)} (dont {sum(g['nb_lignes'] == 1 for g in rows)} d'une ligne)")
    write_jsonl(records)
    write_csv(records)
    write_xlsx(records, rows)
    write_md(records, rows, dropped, log)
    return verify(len(records), len(rows))


if __name__ == "__main__":
    sys.exit(main())
