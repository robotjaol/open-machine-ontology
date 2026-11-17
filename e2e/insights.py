# browser test, insights page with heavy data
import json, os, subprocess, sys, tempfile, time, urllib.request
from playwright.sync_api import sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KIND = "ont"
PORT = "8897"
BASE = "http://127.0.0.1:" + PORT
PASSWORD = "e2e-password-123"
TOKEN = "e2e-token-1234567890"
results = []


def check(name, ok):
    results.append((name, ok))
    print(("PASS " if ok else "FAIL ") + name)


def start():
    if KIND == "ont":
        env = dict(os.environ, PORT=PORT, API_TOKEN=TOKEN, DATA_FILE=os.path.join(tempfile.mkdtemp(), "d.json"), SEED_DEMO="heavy", WEB_DIR=os.path.join(ROOT, "web", "dist"))
        cmd, cwd = [os.path.join(ROOT, "target", "debug", "ontology-server")], ROOT
    else:
        env = dict(os.environ, PORT=PORT, ADMIN_PASSWORD=PASSWORD, AUTH_SECRET="e2e-secret-value-123456", SEED_DEMO="heavy", WEB_DIR=os.path.join(ROOT, "web", "dist"))
        env.pop("DATABASE_URL", None)
        cmd, cwd = ["npx", "tsx", "src/main.ts"], os.path.join(ROOT, "server")
    proc = subprocess.Popen(cmd, cwd=cwd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    for _ in range(240):
        try:
            urllib.request.urlopen(BASE + "/healthz", timeout=1)
            return proc
        except Exception:
            time.sleep(0.5)
    raise RuntimeError("server did not start")


def open_insights(page):
    page.goto(BASE + "/#insights")
    if KIND == "ont":
        page.fill("input[type=password]", TOKEN)
    else:
        page.fill("input[autocomplete=username]", "admin")
        page.fill("input[type=password]", PASSWORD)
    page.click("button[type=submit]")
    page.wait_for_selector(READY, timeout=60000)
    page.wait_for_timeout(1800)


READY = {"erp": "text=Machine health", "crm": "text=Win model", "ont": "text=Plant health"}[KIND]
server = start()
try:
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1440, "height": 900})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        open_insights(page)
        check("insights page renders", True)
        charts = page.locator("svg[role=img]").count()
        check("charts drawn (%d)" % charts, charts >= (4 if KIND == "ont" else 8))
        empty = page.evaluate("[...document.querySelectorAll('svg[role=img]')].filter(s => !s.querySelector('path, circle, rect')).length")
        check("no empty chart", empty == 0)

        # hover shows tooltip
        line = page.locator("svg[role=img][tabindex='0']").first
        line.scroll_into_view_if_needed()
        page.wait_for_timeout(200)
        box = line.bounding_box()
        page.mouse.move(box["x"] + box["width"] * 0.6, box["y"] + box["height"] * 0.5)
        page.wait_for_timeout(200)
        check("line chart hover tooltip", page.locator("[role=status]").count() >= 1)
        page.mouse.move(2, 2)

        # keyboard on chart
        line.focus()
        page.keyboard.press("ArrowRight")
        page.wait_for_timeout(150)
        check("line chart keyboard tooltip", page.locator("[role=status]").count() >= 1)

        # table view
        toggle = page.locator("button:has-text('Table')").first
        toggle.click()
        page.wait_for_timeout(150)
        check("table view opens", page.locator("table th").count() > 0)
        page.locator("button:has-text('Chart')").first.click()

        if KIND == "erp":
            title_before = page.locator("h3").filter(has_text="BLOW").first.inner_text()
            page.locator("button[aria-pressed]:has-text('FILL-02')").first.click()
            page.wait_for_timeout(1500)
            check("machine pick changes chart", page.locator("h3:has-text('FILL-02')").count() >= 1 and "BLOW-03" in title_before)
            check("worst machine is BLOW-03", "BLOW-03" in title_before)
            health = page.locator("button[aria-pressed]:has-text('BLOW-03')").first.inner_text()
            check("planted wear scores risk", "risk" in health)
        elif KIND == "crm":
            page.click("button:has-text('Retrain model')")
            page.wait_for_selector("text=Model trained again", timeout=20000)
            check("retrain works", True)
            auc = page.locator("text=AUC").first.locator("xpath=..").inner_text()
            check("auc shown", "0." in auc)
            check("roc and calibration drawn", page.locator("svg[aria-label^='ROC']").count() == 1 and page.locator("svg[aria-label^='Predicted']").count() == 1)
        else:
            page.locator("button[aria-pressed]:has-text('a2l1w1m1')").first.click()
            page.wait_for_timeout(1500)
            check("machine pick changes chart", page.locator("h3:has-text('a2l1w1m1.temp'), h3:has-text('Temperature')").count() >= 1)
            check("risk machine listed", page.locator("button:has-text('a4l1w1m2')").first.inner_text().find("risk") >= 0)
            page.goto(BASE + "/#graph")
            page.wait_for_selector("text=concepts shown")
            before = page.locator("g[role=button][aria-label]").count()
            page.click("button:has-text('Expand all')")
            page.wait_for_timeout(300)
            after = page.locator("g[role=button][aria-label]").count()
            check("graph folds and expands (%d to %d)" % (before, after), after > before * 5)

        # reduced motion draws at once
        ctx = browser.new_context(viewport={"width": 1440, "height": 900}, reduced_motion="reduce")
        quiet = ctx.new_page()
        open_insights(quiet)
        offsets = quiet.evaluate("[...document.querySelectorAll('path[pathLength]')].map(p => p.getAttribute('stroke-dashoffset'))")
        check("reduced motion draws lines at once", len(offsets) > 0 and all(o == "0" for o in offsets))

        # phone width
        phone = browser.new_context(viewport={"width": 390, "height": 800}).new_page()
        open_insights(phone)
        over = phone.evaluate("document.documentElement.scrollWidth - window.innerWidth")
        check("no sideways scroll on phone (%d)" % over, over <= 1)
        check("no page errors", errors == [])
        browser.close()
finally:
    os.killpg(server.pid, 15)

failed = [name for name, ok in results if not ok]
print("%d passed, %d failed" % (len(results) - len(failed), len(failed)))
sys.exit(1 if failed else 0)
