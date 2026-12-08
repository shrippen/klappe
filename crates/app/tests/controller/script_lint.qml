import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The format check in the window (K-23) with the real controller and text tools: the bar opens,
// the arrows go to each problem and mark it, "Beheben" and "Alle gleichen beheben" are one
// step of the text's undo history each, a clean book says "Keine Formfehler" (in the language of the run) and the bar stays
// open, typing checks again, and a check switched off leaves the bar.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }
    ScreenplayView {
        id: view
        width: 1200
        height: 800
        texts: texts
        controller: ctl
        debounceMs: 50
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function named(item, name) {
        if (item.objectName === name) {
            return item
        }
        for (const child of item.children) {
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    readonly property string book: "INT. SAAL - TAG\n\nilva\nWarte.\n\n\nILVA\nJa. \n"

    Timer {
        id: typed
        interval: 600
        onTriggered: {
            const lint = view.lint
            if (lint.findings.length !== 1 || lint.findings[0].kind !== "edgeSpace") {
                return root.fail("typing checks again: " + JSON.stringify(lint.findings))
            }
            const label = root.named(lint, "lintCount").text
            // In the language of the run: CI runs English.
            if (label !== texts.t("lint.count", { current: 1, total: 1 })) {
                return root.fail("count after typing: " + label)
            }
            // Each of the five can be switched; a name that is none is refused.
            for (const key of ["lowercase_character", "orphan_parenthetical", "double_blank",
                               "edge_space", "heading_without_time"]) {
                if (!ctl.setFormatCheck(key, false) || !ctl.setFormatCheck(key, true)) {
                    return root.fail("setFormatCheck " + key)
                }
            }
            if (ctl.setFormatCheck("nothing", false)) {
                return root.fail("an unknown check was taken")
            }
            // A check switched off in the project dialog is gone from the open bar.
            if (!ctl.setFormatCheck("edge_space", false)) {
                return root.fail("setFormatCheck")
            }
            switched.start()
        }
    }

    Timer {
        id: switched
        interval: 600
        onTriggered: {
            const lint = view.lint
            if (lint.findings.length !== 0) {
                return root.fail("a check switched off leaves the bar: " + JSON.stringify(lint.findings))
            }
            ctl.setFormatCheck("edge_space", true)
            Qt.exit(0)
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            ctl.editScript(root.book)
            const area = view.area
            const lint = view.lint
            lint.restMs = 50
            area.cursorPosition = 0

            lint.open()
            if (!lint.visible || lint.findings.length !== 3) {
                return root.fail("open: " + JSON.stringify(lint.findings))
            }
            if (area.selectedText !== "ilva" || lint.current !== 0) {
                return root.fail("first problem marked: '" + area.selectedText + "' " + lint.current)
            }
            if (lint.findings[0].kind !== "lowercaseCharacter" || lint.findings[1].kind !== "doubleBlank"
                    || lint.findings[2].kind !== "edgeSpace") {
                return root.fail("kinds " + JSON.stringify(lint.findings))
            }

            lint.step(1)
            if (lint.current !== 1) {
                return root.fail("next: " + lint.current)
            }
            lint.step(1)
            if (lint.current !== 2 || area.selectedText !== " ") {
                return root.fail("next again: " + lint.current + " '" + area.selectedText + "'")
            }
            lint.step(1)
            if (lint.current !== 0) {
                return root.fail("wraps to the first: " + lint.current)
            }
            lint.step(-1)
            if (lint.current !== 2) {
                return root.fail("back wraps to the last: " + lint.current)
            }
            lint.step(-1)
            lint.step(-1)
            if (lint.current !== 0) {
                return root.fail("back: " + lint.current)
            }

            // One fix is one step back.
            lint.fix("one")
            if (area.text !== root.book.replace("ilva", "ILVA")) {
                return root.fail("fix one: " + JSON.stringify(area.text))
            }
            if (lint.findings.length !== 2) {
                return root.fail("two left: " + JSON.stringify(lint.findings))
            }
            view.undoText()
            if (area.text !== root.book) {
                return root.fail("undo of one fix: " + JSON.stringify(area.text))
            }

            // All of one kind is one step too; the other kinds stay.
            lint.check()
            lint.show(2)
            lint.fix("same")
            if (area.text !== root.book.replace("Ja. ", "Ja.")) {
                return root.fail("fix same: " + JSON.stringify(area.text))
            }
            view.undoText()
            if (area.text !== root.book) {
                return root.fail("undo of fix same: " + JSON.stringify(area.text))
            }

            // Fixing everything leaves a clean book: the bar says so and stays open.
            lint.check()
            lint.show(0)
            lint.fix("same")
            lint.fix("same")
            lint.fix("same")
            if (area.text !== "INT. SAAL - TAG\n\nILVA\nWarte.\n\nILVA\nJa.\n") {
                return root.fail("all fixed: " + JSON.stringify(area.text))
            }
            if (!lint.visible || lint.findings.length !== 0 || lint.shown !== null) {
                return root.fail("clean book keeps the bar open")
            }
            if (root.named(lint, "lintCount").text !== texts.t("lint.none")) {
                return root.fail("clean text: " + root.named(lint, "lintCount").text)
            }

            // Typing checks again after the rest.
            area.insert(area.length, "x ")
            typed.start()
        }
    }
}
