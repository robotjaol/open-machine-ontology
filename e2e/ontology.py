# browser test, needs built web and server
import json, os, subprocess, tempfile, time, urllib.request
from playwright.sync_api import sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PORT = "8793"
BASE = "http://127.0.0.1:" + PORT
WRITE = "e2e-write-token-123456"
READ = "e2e-read-token-1234567"
DATA = os.path.join(tempfile.mkdtemp(), "data.json")
results = []


def check(name, ok):
    results.append((name, ok))
    print(("PASS " if ok else "FAIL ") + name)


def start(extra=None):
    env = dict(os.environ, PORT=PORT, API_TOKEN=WRITE, READ_TOKEN=READ, DATA_FILE=DATA, WEB_DIR=os.path.join(ROOT, "web", "dist"))
    env.update(extra or {})
    proc = subprocess.Popen([os.path.join(ROOT, "target", "debug", "ontology-server")], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    for _ in range(60):
        try:
            urllib.request.urlopen(BASE + "/healthz", timeout=1)
            return proc
        except Exception:
            time.sleep(0.25)
    raise RuntimeError("server did not start")


def stop(proc):
    proc.terminate()
    proc.wait(timeout=5)


def get(path, token=WRITE):
    request = urllib.request.Request(BASE + path, headers={"authorization": "Bearer " + token})
    return json.loads(urllib.request.urlopen(request, timeout=3).read())


def connect(page, token):
    page.goto(BASE)
    page.fill("input[type=password]", token)
    page.click("button[type=submit]")


server = start({"SEED_DEMO": "1"})
try:
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page()
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        page.goto(BASE)
        page.wait_for_selector("input[type=password]")
        check("token form is shown first", True)
        page.fill("input[type=password]", "wrong-token-value")
        page.click("button[type=submit]")
        page.wait_for_selector("[role=alert]")
        check("wrong token shows error", True)

        page.fill("input[type=password]", WRITE)
        page.click("button[type=submit]")
        page.wait_for_selector("h2:has-text('Overview')")
        check("token opens overview", True)
        page.wait_for_selector("text=Sources running")
        check("overview shows stats", page.locator("text=Concepts").count() >= 1)

        # sources
        page.click("nav >> text=Sources")
        page.wait_for_selector("td:has-text('sim-filler')")
        page.wait_for_selector("td >> text=running", timeout=8000)
        check("seeded simulator is running", True)

        page.click("button:has-text('Add source')")
        page.fill("dialog input >> nth=0", "sim-two")
        page.fill("dialog input >> nth=1", "second sim")
        page.fill("dialog textarea", "Line2_Speed_PV,wave,100,5,30")
        page.click("dialog button:has-text('Add source')")
        page.wait_for_selector("td:has-text('sim-two')")
        check("source added from dialog", True)

        page.click("tr:has-text('sim-two') >> button:has-text('Disable')")
        page.wait_for_selector("tr:has-text('sim-two') >> text=disabled")
        check("source can be disabled", True)

        page.click("tr:has-text('sim-two') >> button:has-text('Delete')")
        page.click("dialog button:has-text('Delete source')")
        page.wait_for_function("document.querySelectorAll('td').length > 0 && !document.body.innerText.includes('sim-two')")
        check("source deleted", True)

        # invalid source
        page.click("button:has-text('Add source')")
        page.fill("dialog input >> nth=0", "bad id!")
        page.fill("dialog input >> nth=1", "bad")
        page.fill("dialog textarea", "A,wave,1,1,10")
        page.click("dialog button:has-text('Add source')")
        page.wait_for_selector("[role=alert]:has-text('id must use')")
        check("server validation reaches the toast", True)
        page.keyboard.press("Escape")

        # mapping and unmapped workflow
        page.click("nav >> text=Tag mapping")
        page.wait_for_selector("td:has-text('Filler1_Temp*')")
        page.wait_for_selector("td:has-text('Filler1_Spare_7')", timeout=8000)
        check("unmapped tag is listed", True)
        page.click("tr:has-text('Filler1_Spare_7') >> button:has-text('Map tag')")
        page.select_option("dialog select >> nth=0", "filler1.count")
        page.click("dialog button:has-text('Save mapping')")
        page.wait_for_selector("tr:has-text('filler1.count')")
        check("unmapped tag mapped", True)

        page.click("tr:has-text('Filler1_Spare_7') >> button:has-text('Edit')")
        page.fill("dialog input >> nth=6", "500")
        page.click("dialog button:has-text('Save mapping')")
        page.wait_for_selector("tr:has-text('Filler1_Spare_7') >> text=500")
        check("mapping edited", True)

        page.click("tr:has-text('Filler1_Spare_7') >> button:has-text('Delete')")
        page.click("dialog button:has-text('Delete mapping')")
        page.wait_for_function("!document.querySelector('tbody').innerText.includes('filler1.count')")
        check("mapping deleted", True)

        # registry
        page.click("nav >> text=Registry")
        page.wait_for_selector("td:has-text('filler1.temp')")
        page.click("button:has-text('Add concept')")
        page.fill("dialog input >> nth=0", "filler1.speed")
        page.fill("dialog input >> nth=1", "Fill Speed")
        page.select_option("dialog select >> nth=0", "parameter")
        page.select_option("dialog select >> nth=1", "filler1")
        page.click("dialog button:has-text('Add concept')")
        page.wait_for_selector("td:has-text('filler1.speed')")
        check("concept added", True)

        page.click("tr:has-text('filler1.speed') >> button:has-text('Edit')")
        page.fill("dialog input >> nth=1", "Fill Speed Renamed")
        page.click("dialog button:has-text('Save concept')")
        page.wait_for_selector("td:has-text('Fill Speed Renamed')")
        check("concept renamed", True)

        page.locator("tr", has_text="Filler 1").first.locator("button:has-text('Delete')").click()
        page.click("dialog button:has-text('Delete concept')")
        page.wait_for_selector("[role=alert]:has-text('children')")
        check("delete with children is refused", True)

        page.click("tr:has-text('filler1.speed') >> button:has-text('Delete')")
        page.click("dialog button:has-text('Delete concept')")
        page.wait_for_function("![...document.querySelectorAll('td')].some(td => td.innerText.includes('filler1.speed'))")
        check("concept deleted", True)

        selects = page.locator("main select")
        selects.nth(0).select_option("filler1")
        selects.nth(2).select_option("filler1.alarm")
        page.click("button:has-text('Add relation')")
        page.wait_for_selector("td:has-text('hasPart')")
        check("relation added", True)
        page.click("tr:has-text('hasPart') >> button:has-text('Delete')")
        page.click("dialog button:has-text('Delete relation')")
        page.wait_for_function("![...document.querySelectorAll('td')].some(td => td.innerText.includes('hasPart'))")
        check("relation deleted", True)

        # graph
        page.click("nav >> text=Graph")
        page.wait_for_selector("svg[aria-label^='Ontology']")
        page.click("g[aria-label='Filler 1']")
        page.wait_for_selector("aside >> text=filler1")
        check("graph node shows details", True)

        # live values
        page.click("nav >> text=Live values")
        page.wait_for_selector("td:has-text('filler1.temp')", timeout=8000)
        page.wait_for_selector("svg[aria-label^='Trend']", timeout=12000)
        check("live page shows trend", True)

        # theme
        page.locator("button[aria-label='Switch to dark theme']:visible").first.click()
        check("dark theme applies", page.evaluate("document.documentElement.classList.contains('dark')"))

        # reload keeps page
        page.reload()
        page.wait_for_selector("h2:has-text('Live values')")
        check("reload keeps token and page", True)

        # sign out
        page.locator("button[aria-label='Sign out']:visible").first.click()
        page.wait_for_selector("input[type=password]")
        check("sign out returns to token form", True)

        # reader
        page.fill("input[type=password]", READ)
        page.click("button[type=submit]")
        page.wait_for_selector("nav >> text=Sources")
        page.click("nav >> text=Sources")
        page.wait_for_selector("td:has-text('sim-filler')")
        check("reader sees no edit buttons", page.locator("button:has-text('Add source')").count() == 0 and page.locator("button:has-text('Delete')").count() == 0)
        check("no page errors", errors == [])
        browser.close()

    # restart keeps data
    stop(server)
    server = start()
    rules = get("/v1/mappings")
    patterns = [rule["pattern"] for rule in rules]
    check("mappings survive restart", "Filler1_Temp*" in patterns and "Filler1_Spare_7" not in patterns)
    sources = get("/v1/sources")
    check("sources survive restart", [item["id"] for item in sources] == ["sim-filler"])
    check("concept edits survive restart", all(c["id"] != "filler1.speed" for c in get("/v1/ontology")["concepts"]))

    # start rules
    stop(server)
    refused = subprocess.run([os.path.join(ROOT, "target", "debug", "ontology-server")], env=dict(os.environ, PORT=PORT, API_TOKEN="", AUTH_DISABLED=""), capture_output=True, timeout=5)
    check("server refuses to start without token", refused.returncode != 0)
    short = subprocess.run([os.path.join(ROOT, "target", "debug", "ontology-server")], env=dict(os.environ, PORT=PORT, API_TOKEN="short"), capture_output=True, timeout=5)
    check("server refuses a short token", short.returncode != 0)
finally:
    try:
        stop(server)
    except Exception:
        pass

failed = [name for name, ok in results if not ok]
print("%d checks, %d failed" % (len(results), len(failed)))
raise SystemExit(1 if failed else 0)
