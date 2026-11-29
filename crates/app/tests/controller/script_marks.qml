import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// D-36: the marks a copy writes around its emphasis, and the marks the key writes in pairs in
// the source view, are the ones Ctrl+B writes over a selection: `***` for bold italic, the
// underline outside the stars (`_**x**_`).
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

    function sourceLine(line) {
        return view.doc.read().split("\n")[line]
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            const area = view.area
            const doc = view.doc

            ctl.editScript("***bk*** _u_ _**bu**_ end\n\nHallo\n")

            // The shown line is `bk u bu end`.
            const copies = [[0, 2, "***bk***"], [3, 4, "_u_"], [5, 7, "_**bu**_"], [1, 6, "***k*** _u_ _**b**_"]]
            for (const [from, to, want] of copies) {
                area.select(from, to)
                if (doc.selectedSource() !== want) {
                    return root.fail("copy of " + from + ".." + to + ": " + doc.selectedSource())
                }
            }

            // Ctrl+B over a selection writes the same marks around bold, italic and underline.
            area.select(area.text.indexOf("Hallo"), area.text.indexOf("Hallo") + 5)
            doc.toggleMark("bold")
            doc.toggleMark("italic")
            doc.toggleMark("underline")
            if (sourceLine(2) !== "_***Hallo***_") {
                return root.fail("all three over a selection: " + JSON.stringify(sourceLine(2)))
            }

            // The source view: a key without a selection writes the marks in pairs, the cursor
            // between them.
            doc.setView(ScriptDoc.View.Source)
            const at = doc.read().indexOf("_***Hallo***_")
            for (const [mark, pair] of [["bold", "**"], ["italic", "*"], ["underline", "_"]]) {
                doc.setCursor(at)
                doc.toggleMark(mark)
                if (sourceLine(2) !== pair + pair + "_***Hallo***_" || doc.cursor !== at + pair.length) {
                    return root.fail(mark + " pair: " + JSON.stringify(sourceLine(2)) + ", cursor " + doc.cursor)
                }
                view.undoText()
            }
            Qt.exit(0)
        }
    }
}
