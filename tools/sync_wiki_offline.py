#!/usr/bin/env python3
"""
FischWiki v1.2.1 本地离线缓存同步工具
用途：在有网络的电脑上运行一次，从 https://fischipedia.org 批量抓取 16 个分类下
     所有条目的完整 Wiki 页面数据，写入本地离线缓存 %LOCALAPPDATA%\FischWikiDesktop\31\wikiDetails.js。
     完成后 FischWiki-1.2.1.exe 即可完全断网离线查看所有完整详情页。

用法：
  1. 先运行一次 FischWiki-1.2.1.exe（让程序自动解压 31 目录）后关闭程序。
  2. 在命令行运行：python sync_wiki_offline.py
  3. 支持 Ctrl+C 中断后断点续传（已抓取的条目会自动跳过）。
"""
import os, re, sys, json, time, urllib.request, urllib.parse
from concurrent.futures import ThreadPoolExecutor, as_completed

V7_DIR = os.path.join(os.environ.get("LOCALAPPDATA", "."), "FischWikiDesktop", "31")
OUT_JS = os.path.join(V7_DIR, "wikiDetails.js")
STATE_JSON = os.path.join(V7_DIR, "_wiki_sync_cache.json")
API_URLS = [
    "https://fischipedia.org/w/api.php",
    "https://fischipedia.org/api.php",
]
DETAIL_CATS = [0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 18]
HEADERS = {"User-Agent": "FischWikiDesktopOfflineSync/1.3 (local cache builder)"}


def collect_slugs():
    slugs = set()
    data_js = os.path.join(V7_DIR, "data.js")
    pages_js = os.path.join(V7_DIR, "pages.js")
    if not (os.path.exists(data_js) and os.path.exists(pages_js)):
        print(f"[错误] 找不到目录 {V7_DIR}，请先打开一次 FischWiki-1.2.1.exe 再关闭。")
        sys.exit(1)

    with open(data_js, "r", encoding="utf-8") as f:
        dj = f.read()
    for m in re.finditer(r'https://fischipedia\.org/wiki/([^"\\?#]+)', dj):
        s = urllib.parse.unquote(m.group(1)).replace(" ", "_")
        if not s.startswith(("File:", "Special:", "Category:", "Talk:", "Version_")):
            slugs.add(s)

    with open(pages_js, "r", encoding="utf-8") as f:
        pj = f.read()
    bundled = json.loads(pj[pj.index("["):].rstrip(";\n "))
    for pi in DETAIL_CATS:
        if pi >= len(bundled):
            continue
        for m in re.finditer(r'https://fischipedia\.org/wiki/([^"\\?#]+)', bundled[pi]):
            s = urllib.parse.unquote(m.group(1)).replace(" ", "_")
            if not s.startswith(("File:", "Special:", "Category:", "Talk:", "Version_")):
                slugs.add(s)

    return sorted(slugs)


def fetch_one(slug):
    qs = urllib.parse.urlencode({
        "action": "parse",
        "page": slug,
        "redirects": "1",
        "prop": "text|displaytitle",
        "disableeditsection": "1",
        "disabletoc": "1",
        "format": "json",
        "formatversion": "2",
    })
    for ep in API_URLS:
        for attempt in range(2):
            try:
                req = urllib.request.Request(f"{ep}?{qs}", headers=HEADERS)
                with urllib.request.urlopen(req, timeout=15) as resp:
                    j = json.loads(resp.read().decode("utf-8"))
                if j.get("parse", {}).get("text"):
                    html = j["parse"]["text"]
                    # 精简无用标签减小缓存体积
                    html = re.sub(r'<(style|script)\b[^>]*>.*?</\1>', '', html, flags=re.S | re.I)
                    return slug, {"title": j["parse"].get("title", slug.replace("_", " ")), "html": html}
                if j.get("error"):
                    return slug, None
            except Exception:
                time.sleep(0.5 * (attempt + 1))
    return slug, None


def save_outputs(cache):
    with open(STATE_JSON, "w", encoding="utf-8") as f:
        json.dump(cache, f, ensure_ascii=False, separators=(",", ":"))
    valid = {k: v for k, v in cache.items() if v}
    with open(OUT_JS, "w", encoding="utf-8") as f:
        f.write("const wikiDetails=")
        json.dump(valid, f, ensure_ascii=False, separators=(",", ":"))
        f.write(";\n")


def main():
    slugs = collect_slugs()
    cache = {}
    if os.path.exists(STATE_JSON):
        try:
            with open(STATE_JSON, "r", encoding="utf-8") as f:
                cache = json.load(f)
        except Exception:
            cache = {}

    todo = [s for s in slugs if s not in cache]
    print(f"共识别条目 {len(slugs)} 个，已缓存 {len(cache)} 个，本次待抓取 {len(todo)} 个。")
    if not todo:
        save_outputs(cache)
        print(f"全部已缓存！离线文件已更新：{OUT_JS}")
        return

    done = 0
    ok = 0
    try:
        with ThreadPoolExecutor(max_workers=6) as pool:
            futs = {pool.submit(fetch_one, s): s for s in todo}
            for fut in as_completed(futs):
                slug, data = fut.result()
                cache[slug] = data
                done += 1
                if data:
                    ok += 1
                if done % 50 == 0 or done == len(todo):
                    save_outputs(cache)
                    print(f"进度: {done}/{len(todo)} (成功 {ok}) -> 已保存本地缓存")
    except KeyboardInterrupt:
        print("\n检测到中断，正在保存已抓取的本地缓存...")
        save_outputs(cache)
        print("已保存，下次运行将自动断点续传。")
        return

    save_outputs(cache)
    print(f"\n完成！共写入离线缓存：{OUT_JS}")
    print("现在可以完全断网打开 FischWiki-1.2.1.exe 查看全部完整 Wiki 详情页。")


if __name__ == "__main__":
    main()
