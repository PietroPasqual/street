#!/usr/bin/env python3
"""Gera core/data/sf6/moves.json com os golpes do SF6 na wiki SuperCombo e o que mudou desde o patch anterior.

Rode quando sair um patch, depois que a wiki atualizar as páginas:

    python3 tools/golpes.py --patch 2.0510 --data 17/12/2026 --antes 2026-12-16

`--antes` é o último dia do patch velho: o comparativo é entre a página da wiki naquele dia e a de agora.
Valores que a nota oficial traz e a wiki ainda não trocou ficam em tools/golpes-oficial.json, como [velho, novo]: o
novo só entra enquanto a wiki mostra o velho. Troque o arquivo a cada patch.
`--cache PASTA` guarda as páginas baixadas, para rodar de novo sem baixar.
Só usa a biblioteca padrão. O texto da wiki é tratado como dado: nada dele é executado.
"""
import argparse
import html
import json
import pathlib
import re
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

API = "https://wiki.supercombo.gg/api.php"
DATA = pathlib.Path(__file__).resolve().parent.parent / "core/data/sf6"
# o nome da página, quando não é o id com a primeira letra maiúscula
PAGES = {
    "aki": "A.K.I.", "c-viper": "C.Viper", "dee-jay": "Dee Jay", "e-honda": "E.Honda",
    "m-bison": "M.Bison", "chun-li": "Chun-Li", "jp": "JP",
}
OFFICIAL = json.loads((pathlib.Path(__file__).resolve().parent / "golpes-oficial.json").read_text())
# campo da wiki -> posição na linha do arquivo
FIELDS = ("startup", "active", "recovery", "total", "guard", "hitAdv", "blockAdv", "cancel")
# o que não interessa: provocações, Drive Parry e Drive Rush
SKIP = re.compile(r"PPPKKK|MPMK|^66$")


def fetch(page, before):
    query = {
        "action": "query", "format": "json", "prop": "revisions", "rvprop": "content", "rvslots": "main",
        "rvlimit": 1, "redirects": 1, "titles": f"Street Fighter 6/{page}/Data",
    }
    if before:
        query["rvstart"] = f"{before}T23:59:59Z"
    request = urllib.request.Request(
        f"{API}?{urllib.parse.urlencode(query)}", headers={"User-Agent": "Mozilla/5.0 (compatible; frame data reader)"}
    )
    for wait in (2, 5, 10, None):
        try:
            with urllib.request.urlopen(request, timeout=40) as answer:
                pages = json.load(answer)["query"]["pages"]
            return next(iter(pages.values()))["revisions"][0]["slots"]["main"]["*"]
        except OSError:
            if wait is None:
                raise
            time.sleep(wait)


def page_text(page, before, cache):
    file = cache / f"{page}.{before or 'agora'}.txt" if cache else None
    if file and file.exists():
        return file.read_text()
    text = fetch(page, before)
    if file:
        file.write_text(text)
    return text


def clean(value):
    """Tira cores, links e etiquetas da wiki: `{{sf6-adv|M|-3}}` vira `-3`."""
    value = re.sub(r"\{\{\s*sf6-adv\s*\|[^|{}]*\|([^{}]*)\}\}", r"\1", value)
    for _ in range(3):
        value = re.sub(r"\{\{[^{}|]*\|(?:[^{}|]*\|)*([^{}|]*)\}\}", r"\1", value)
    value = re.sub(r"<[^>]*>", " ", value).replace("'''", "").replace("''", "")
    value = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", value)
    value = re.sub(r"\s+", " ", html.unescape(value)).strip()
    return "" if value == "-" else value


def read_moves(text):
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    for start in re.finditer(r"\{\{\s*FrameData-SF6", text):
        at, depth = start.end(), 1
        while depth and at < len(text):
            step = {"{{": 1, "}}": -1}.get(text[at:at + 2], 0)
            depth += step
            at += 2 if step else 1
        move = {}
        for part in re.split(r"\n\s*\|", text[start.end():at - 2]):
            if "=" in part:
                key, value = part.split("=", 1)
                move[key.strip().lstrip("|").strip()] = clean(value)
        if move.get("input") and not SKIP.search(move["input"]):
            yield move


# ---------- comando do Moderno na escrita do app: "236H or 5S" -> "SP", "A[4S]" -> "Auto+4SP" ----------


def modern_press(press, strength):
    press = press.replace("360+", "360").replace("720+", "720").replace("{", "").replace("}", "")
    auto = re.fullmatch(r"(j\.)?A\[(.*)\]", press)
    if auto:
        press = (auto[1] or "") + auto[2]
    press = re.sub(r"(\d)(/\d)+(?=[A-Z])", r"\1", press)
    parts = re.fullmatch(r"(j\.)?((?:\[\d\])?\d*)(\[?)([A-Z]+)(\]?)", press)
    if not parts:
        return None
    air, motion, opened, button, closed = parts[1] or "", *parts.groups()[1:]
    simple = "S" in button
    if simple and motion == "5":
        motion = ""
    button = {"S": "SP", "HS": "SP+H", "X": strength or "L", "XX": "L+M", "DI": "DI"}.get(button) or "+".join(button)
    # o botão de especial primeiro, depois o que dispensa o Auto
    return (not simple, bool(auto)), f"{'Auto+' if auto else ''}{air}{motion}{opened}{button}{closed}"


def modern(move):
    """O jeito mais simples de soltar o golpe no Moderno; vazio se ele não existe lá (ou só sai numa sequência)."""
    found = []
    strength = re.search(r"([LMH])[PK]\W*$", move["input"])
    for option in re.sub(r"\s*\([^)]*\)", "", move.get("modern", "")).split(" or "):
        if "~" not in option:
            for one in re.split(r"(?<=[A-Z\]])/", option.strip()):
                found.append(modern_press(one, strength and strength[1]))
    found = sorted((x for x in found if x), key=lambda x: x[0])
    return found[0][1] if found else ""


def apply_official(name, move, field, value, past):
    """O valor da nota oficial enquanto a wiki mostra o velho: (valor, o que era antes).

    O golpe é achado pelo comando ou, quando dois dividem o mesmo comando, pelo nome."""
    golpes, move_input = OFFICIAL["golpes"].get(name, {}), move["input"]
    old, new = {**golpes.get(move_input, {}), **golpes.get(move.get("name", ""), {})}.get(field, (None, None))
    if old is None or value == new:
        return value, past
    if value != old:
        print(f"{name} {move_input} {field}: a wiki mostra {value!r}, nem {old!r} nem {new!r}; ficou o da wiki")
        return value, past
    return new, past or old


def fighter(entry):
    (name, before, cache) = entry
    page = PAGES.get(name, name.capitalize())
    key = lambda move: (move["input"], move.get("name", ""))
    old = {key(m): m for m in read_moves(page_text(page, before, cache))}
    rows = []
    for move in read_moves(page_text(page, None, cache)):
        past = dict(old.get(key(move), {}))
        values = []
        for field in FIELDS:
            value, past[field] = apply_official(name, move, field, move.get(field, ""), past.get(field))
            values.append(value)
        command, _ = apply_official(name, move, "modern", modern(move), None)
        row = [move["input"], move.get("name", ""), command, *values]
        # campo que estava vazio é a wiki se completando, não o golpe mudando
        changed = {str(i): past[f] for i, f in enumerate(FIELDS) if past.get(f) and past[f] != values[i]}
        rows.append([*row, changed] if changed else row)
    dash = re.search(r"fwdDashSpd\s*=\s*(\d+)", page_text(page, None, cache))
    return name, int(dash[1]), rows


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--patch", required=True, help="versão atual do jogo")
    args.add_argument("--data", required=True, help="dia do patch, dd/mm/aaaa")
    args.add_argument("--antes", required=True, help="último dia do patch anterior, aaaa-mm-dd")
    args.add_argument("--cache", type=pathlib.Path)
    args = args.parse_args()
    if args.patch != OFFICIAL["patch"]:
        args.error(f"tools/golpes-oficial.json é do patch {OFFICIAL['patch']}: atualize para o {args.patch}")
    if args.cache:
        args.cache.mkdir(parents=True, exist_ok=True)
    roster = [c["id"] for c in json.loads((DATA / "characters.json").read_text())]
    with ThreadPoolExecutor(4) as pool:
        fighters = sorted(pool.map(fighter, [(name, args.antes, args.cache) for name in roster]))
    head = {"patch": args.patch, "date": args.data, "checked": time.strftime("%d/%m/%Y")}
    line = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    body = ",\n".join(
        f'{line(n)}:{{"dash":{dash},"moves":[\n{",\n".join(map(line, rows))}\n]}}' for n, dash, rows in fighters
    )
    (DATA / "moves.json").write_text(f'{line(head)[:-1]},"fighters":{{\n{body}\n}}}}\n', newline="\n")
    moves = [row for _, _, rows in fighters for row in rows]
    print(f"{len(fighters)} lutadores, {len(moves)} golpes, {sum(isinstance(r[-1], dict) for r in moves)} mudaram")


if __name__ == "__main__":
    main()
