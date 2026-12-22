import QtQuick
import QtTest
import Kante
import "../../qml"

// AbzugPage with a fake controller: the page in its states (empty, ready, running, ok, failed
// with a list), what is locked while it runs, and the question when the window closes.
TestCase {
    id: tc
    name: "AbzugPage"
    width: 700
    height: 900
    when: windowShown
    visible: true

    TestTexts { id: de }
    TestTexts { id: en; language: "en" }
    FakeController { id: fake }
    SignalSpy { id: quitSpy; signalName: "quitNow" }

    Binding { target: KanteStyle; property: "kind"; value: KanteStyle.Kind.Kante }

    readonly property var card: ({path: "/run/media/u/A001", name: "A001", files: 1240, bytes: 215000000000})
    readonly property var targets: [
        {path: "/mnt/ssd1", free: 1200000000000, missing: false},
        {path: "/mnt/ssd2", free: 480000000000, missing: false}
    ]

    Component {
        id: pageComponent
        AbzugPage {
            width: 700
            height: 900
            controller: fake
            texts: de
        }
    }

    function init() {
        fake.state = "idle"
        fake.cardsJson = "[]"
        fake.cardJson = "null"
        fake.targetsJson = "[]"
        fake.projectJson = "null"
        fake.gap = "gap.card"
        fake.progressJson = ""
        fake.outcomeJson = ""
        fake.settingsNotice = ""
        fake.previewJson = JSON.stringify({example: "2026-12-06/A001/…", fault: null})
        fake.proxyFolder = false
        fake.calls = []
        de.language = "de"
    }

    function make() {
        const page = createTemporaryObject(pageComponent, tc)
        verify(page)
        return page
    }

    function find(item, name) {
        if (item.objectName === name) {
            return item
        }
        for (let i = 0; i < item.children.length; ++i) {
            const found = find(item.children[i], name)
            if (found) {
                return found
            }
        }
        return null
    }

    function findAll(item, name, into) {
        if (item.objectName === name) {
            into.push(item)
        }
        for (let i = 0; i < item.children.length; ++i) {
            findAll(item.children[i], name, into)
        }
        return into
    }

    function ready() {
        fake.cardsJson = JSON.stringify([{name: "A001", path: card.path}])
        fake.cardJson = JSON.stringify(card)
        fake.targetsJson = JSON.stringify(targets)
        fake.gap = ""
    }

    function test_empty() {
        const page = make()

        verify(find(page, "cardNone").visible)
        compare(find(page, "cardNone").text, "Keine Karte erkannt. Stecke eine Karte ein oder wähle einen Ordner.")
        verify(find(page, "targetNone").visible)
        compare(find(page, "start").enabled, false)
        verify(find(page, "gap").visible)
        compare(find(page, "gap").text, "Wähle eine Karte.")
        compare(find(page, "run").visible, false)
        compare(find(page, "result").visible, false)
        compare(find(page, "stopAsk").visible, false)
    }

    function test_ready_starts_only_on_click() {
        ready()
        const page = make()

        compare(find(page, "cardCount").text, "1240 Dateien, 215 GB")
        compare(find(page, "cardName").text, "A001")
        compare(findAll(page, "targetPath", []).length, 2)
        compare(findAll(page, "targetState", [])[0].text, "1,2 TB frei")
        compare(find(page, "templateExample").text, "Beispiel: 2026-12-06/A001/…")
        compare(find(page, "start").enabled, true)
        compare(find(page, "gap").visible, false)
        compare(fake.calls.length, 0)

        find(page, "start").clicked()

        compare(fake.calls.length, 1)
        compare(fake.calls[0][0], "start")
    }

    function test_a_missing_target_is_marked() {
        ready()
        fake.targetsJson = JSON.stringify([targets[0], {path: "/mnt/ssd2", free: null, missing: true}])
        fake.gap = "gap.missing"
        const page = make()

        compare(findAll(page, "targetState", [])[1].text, "fehlt")
        compare(find(page, "start").enabled, false)
        compare(find(page, "gap").text, "Ein Ziel fehlt. Stecke die Platte ein oder entferne das Ziel.")
    }

    function test_a_target_can_be_removed() {
        ready()
        const page = make()

        findAll(page, "targetRemove", [])[1].clicked()

        compare(fake.calls[0][0], "removeTarget")
        compare(fake.calls[0][1], 1)
    }

    function test_a_bad_template_shows_inline() {
        ready()
        fake.previewJson = JSON.stringify({example: "", fault: "syntax"})
        fake.gap = "gap.template"
        const page = make()

        verify(find(page, "templateFault").visible)
        verify(find(page, "templateFault").text.indexOf("ungültig") >= 0)
        compare(find(page, "templateExample").visible, false)
        compare(find(page, "templateField").invalid, true)
    }

    function test_the_proxy_switch_is_off_and_tells_the_controller() {
        ready()
        const page = make()
        const proxies = find(page, "proxyFolder")
        compare(proxies.checked, false)

        proxies.toggle()
        proxies.toggled()

        compare(fake.calls[0][0], "setProxies")
        compare(fake.calls[0][1], true)
    }

    function test_the_proxy_switch_shows_what_is_kept() {
        ready()
        fake.proxyFolder = true

        compare(find(make(), "proxyFolder").checked, true)
    }

    function test_a_project_without_projekt_toml_is_flagged() {
        ready()
        fake.projectJson = JSON.stringify({path: "/film/leer", valid: false})
        fake.gap = "gap.project"
        const page = make()

        compare(find(page, "projectPath").text, "/film/leer")
        verify(find(page, "projectInvalid").visible)
        find(page, "projectClear").clicked()
        compare(fake.calls[0][0], "setProject")
        compare(fake.calls[0][1], "")
    }

    function test_running_shows_progress_and_locks_the_inputs() {
        ready()
        fake.state = "running"
        fake.progressJson = JSON.stringify({
            phase: "copy", file: 3, files: 12, name: "C0003.MP4",
            bytes_done: 50000000000, bytes_total: 215000000000,
            bytes_per_s: 250000000, left_s: 660
        })
        const page = make()

        verify(find(page, "run").visible)
        compare(find(page, "start").visible, false)
        compare(find(page, "runLine").text, "Kopiere Datei 3 von 12: C0003.MP4")
        compare(find(page, "runBytes").text, "50 GB von 215 GB")
        compare(find(page, "runSpeed").text, "250 MB/s")
        compare(find(page, "runLeft").text, "noch 11 min 0 s")
        const bars = findAll(page, "runBar", [])
        compare(bars.length, 2)
        compare(bars[0].indeterminate, false)
        fuzzyCompare(bars[1].value, 50 / 215 / 2, 0.001)
        compare(find(page, "targetAdd").enabled, false)
        compare(findAll(page, "targetRemove", [])[0].enabled, false)
        compare(find(page, "templateField").enabled, false)
        compare(find(page, "proxyFolder").enabled, false)
        compare(find(page, "cardFolder").enabled, false)
        compare(find(page, "projectPick").enabled, false)
    }

    function test_the_check_is_the_second_half_of_the_bar() {
        ready()
        fake.state = "running"
        fake.progressJson = JSON.stringify({
            phase: "verify", file: 6, files: 12, name: "C0006.MP4",
            bytes_done: 0, bytes_total: 0, bytes_per_s: 0, left_s: null
        })
        const page = make()

        compare(find(page, "runLine").text, "Prüfe Datei 6 von 12: C0006.MP4")
        fuzzyCompare(findAll(page, "runBar", [])[0].value, 0.75, 0.001)
        compare(find(page, "runBytes").visible, false)
    }

    function test_a_run_before_its_first_step_waits() {
        ready()
        fake.state = "running"
        const page = make()

        compare(findAll(page, "runBar", [])[0].indeterminate, true)
    }

    function test_finished_ok_is_green() {
        ready()
        fake.state = "finished"
        fake.outcomeJson = JSON.stringify({
            state: "ok", error: null, files: 1240, bytes: 215000000000,
            copied: 2480, skipped: 0, conflicts: 0, failures: 0, problems: []
        })
        const page = make()

        verify(find(page, "result").visible)
        const banner = find(page, "resultBanner")
        compare(banner.kind, KanteCallout.Kind.Ok)
        compare(banner.title, "Fertig: 1240 Dateien, 215 GB. Alle Kopien sind von der Platte geprüft.")
        compare(findAll(page, "problem", []).length, 0)
        compare(find(page, "run").visible, false)

        find(page, "again").clicked()
        compare(fake.calls[0][0], "again")
    }

    function finished(replaced) {
        ready()
        fake.state = "finished"
        fake.outcomeJson = JSON.stringify({
            state: "ok", error: null, files: 1, bytes: 2,
            copied: 2, skipped: 0, conflicts: 0, failures: 0, problems: [],
            replaced_device: replaced
        })
        return make()
    }

    function test_a_replaced_device_id_is_told() {
        const page = finished("geraet.unbrauchbar")

        const line = find(page, "deviceNotice")
        verify(line)
        verify(line.visible)
        compare(line.text, "Gerätekennung war unbrauchbar, neue angelegt; alte Datei: geraet.unbrauchbar")
        verify(!Qt.colorEqual(line.color, KanteStyle.negativeTextColor))
        compare(find(page, "resultBanner").kind, KanteCallout.Kind.Ok)
    }

    function test_without_a_replaced_device_id_there_is_no_line() {
        const page = finished(null)

        const line = find(page, "deviceNotice")
        verify(line)
        compare(line.visible, false)
    }

    function test_finished_failed_lists_the_problems() {
        ready()
        fake.state = "finished"
        fake.outcomeJson = JSON.stringify({
            state: "failed", error: null, files: 1240, bytes: 215000000000,
            copied: 2470, skipped: 0, conflicts: 0, failures: 2,
            problems: ["/mnt/ssd1/A001/C0003.MP4: checksum differs", "/mnt/ssd2/A001/C0009.MP4: no space left"]
        })
        const page = make()

        compare(find(page, "resultBanner").kind, KanteCallout.Kind.Danger)
        const problems = findAll(page, "problem", [])
        compare(problems.length, 2)
        compare(problems[1].text, "/mnt/ssd2/A001/C0009.MP4: no space left")
    }

    function test_finished_with_conflicts_is_a_warning() {
        ready()
        fake.state = "finished"
        fake.outcomeJson = JSON.stringify({
            state: "conflict", error: null, files: 3, bytes: 900,
            copied: 4, skipped: 1, conflicts: 1, failures: 0,
            problems: ["/mnt/ssd1/A001/INDEX.BIN: exists and differs"]
        })
        const page = make()

        compare(find(page, "resultBanner").kind, KanteCallout.Kind.Warn)
        compare(findAll(page, "problem", []).length, 1)
    }

    function test_a_refused_run_shows_the_reason() {
        ready()
        fake.state = "finished"
        fake.outcomeJson = JSON.stringify({
            state: "failed", error: "target is the card", files: 0, bytes: 0,
            copied: 0, skipped: 0, conflicts: 0, failures: 0, problems: []
        })
        const page = make()

        compare(find(page, "resultBanner").kind, KanteCallout.Kind.Danger)
        verify(find(page, "resultBanner").title.indexOf("target is the card") >= 0)
    }

    function test_closing_during_a_run_asks_in_the_page() {
        ready()
        fake.state = "running"
        const page = make()
        quitSpy.target = page
        quitSpy.clear()

        compare(find(page, "stopAsk").visible, false)
        page.askStop = true
        verify(find(page, "stopAsk").visible)

        find(page, "stopKeep").clicked()
        compare(page.askStop, false)
        compare(find(page, "stopAsk").visible, false)

        page.askStop = true
        find(page, "stopQuit").clicked()
        compare(quitSpy.count, 1)
    }

    function test_the_question_does_not_outlive_the_run() {
        ready()
        fake.state = "running"
        const page = make()

        page.askStop = true
        verify(find(page, "stopAsk").visible)
        fake.state = "finished"
        fake.state = "idle"
        fake.state = "running"

        compare(page.askStop, false)
        compare(find(page, "stopAsk").visible, false)
    }

    function test_a_broken_settings_file_is_told() {
        ready()
        const page = make()
        compare(find(page, "settingsNotice").visible, false)

        fake.settingsNotice = "/home/u/.config/klappe/abzug-fenster.yaml"

        verify(find(page, "settingsNotice").visible)
        verify(find(page, "settingsNotice").text.indexOf("unlesbar") >= 0)
        verify(find(page, "settingsNotice").text.indexOf("abzug-fenster.yaml") >= 0)

    }

    function test_no_question_without_a_run() {
        ready()
        const page = make()

        page.askStop = true

        compare(find(page, "stopAsk").visible, false)
    }

    function test_english() {
        ready()
        const page = createTemporaryObject(pageComponent, tc, {texts: en})

        compare(find(page, "cardCount").text, "1240 files, 215 GB")
        compare(findAll(page, "targetState", [])[0].text, "1.2 TB free")
        compare(find(page, "start").text, "Offload")
    }
}
