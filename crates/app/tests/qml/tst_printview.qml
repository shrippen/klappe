import QtQuick
import QtTest
import "../../qml"
import Kante

// PrintView (D-15, D-36): the pages as they print; emphasis shows as bold, italic and an
// underline, never as marks.
TestCase {
    id: tc
    name: "PrintView"
    width: 900
    height: 600
    when: windowShown
    visible: true

    readonly property var sheet: ({
        fontPt: 12, ascentPt: 10,
        pages: [{ width: 595, height: 842, boxes: [
            { x: 108, y: 72, width: 57.6, height: 12, color: "#aac4e0" }
        ], texts: [
            { x: 108, y: 82, bold: false, italic: false, underline: false, text: "Sie ist ", shaded: true },
            { x: 165.6, y: 82, bold: true, italic: false, underline: false, text: "sehr" },
            { x: 201.6, y: 82, bold: false, italic: true, underline: false, text: "müde" },
            { x: 266.4, y: 82, bold: true, italic: true, underline: true, text: "allein" }
        ] }]
    })

    QtObject {
        id: fake
        function scriptPrintJson() { return JSON.stringify(tc.sheet) }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        PrintView { width: 700; height: 500; texts: de; controller: fake }
    }

    function line(view, index) {
        const page = view.itemAtIndex(0)
        verify(page)
        return findChild(page, "line." + index)
    }

    function test_emphasis_shows_as_face_and_underline() {
        const view = createTemporaryObject(viewComponent, tc)
        view.reload()
        wait(50)

        const plain = line(view, 0)
        verify(plain)
        compare(plain.text, "Sie ist ")
        verify(!plain.font.bold && !plain.font.italic && !plain.font.underline)

        verify(line(view, 1).font.bold)
        verify(!line(view, 1).font.italic)
        verify(line(view, 2).font.italic)
        verify(!line(view, 2).font.underline)

        const both = line(view, 3)
        verify(both.font.bold && both.font.italic && both.font.underline)
        compare(both.text, "allein")
    }

    function test_a_field_lies_under_its_text_in_dark_ink() {
        const view = createTemporaryObject(viewComponent, tc)
        view.reload()
        wait(50)

        const field = findChild(view.itemAtIndex(0), "box.0")
        verify(field)
        compare(field.width, 57.6)
        compare(field.y, 72)
        verify(Qt.colorEqual(field.color, "#aac4e0"))
        verify(Qt.colorEqual(line(view, 0).color, KanteStyle.stripInk))
        verify(Qt.colorEqual(line(view, 1).color, KanteStyle.textColor))
    }

    Component {
        id: narrowComponent
        PrintView { width: 400; height: 535; texts: de; controller: fake }
    }

    // A page about as high as the view: the bar must not come and go, resizing the page each
    // time (review of #608: 93 changes a second).
    function test_the_bar_settles_at_a_page_high_view() {
        const view = createTemporaryObject(narrowComponent, tc)
        view.reload()
        wait(100)
        let flips = 0
        view.shownChanged.connect(() => flips++)

        wait(500)

        compare(flips, 0)
    }

    readonly property var marked: ({
        fontPt: 12, ascentPt: 10,
        pages: [{ width: 595, height: 842,
            boxes: [{ x: 108, y: 396, width: 57.6, height: 12, color: "#aac4e0" }],
            texts: [{ x: 108, y: 406, bold: false, italic: false, underline: false,
                text: "ANNA", shaded: true }],
            watermark: { x: 100, y: 700, size: 40, angle: 54.7, text: "Alma Ostwald" } }]
    })

    QtObject {
        id: markedFake
        function scriptPrintJson() { return JSON.stringify(tc.marked) }
    }

    Component {
        id: markedComponent
        PrintView { width: 700; height: 500; texts: de; controller: markedFake }
    }

    // K-16: the recipient's name stands where the PDF has it, its baseline rising from x, y.
    function test_the_watermark_stands_as_in_the_pdf() {
        const view = createTemporaryObject(markedComponent, tc)
        view.reload()
        wait(50)

        const page = view.itemAtIndex(0)
        verify(page)
        const mark = findChild(page, "watermark")
        verify(mark)
        compare(mark.text, "Alma Ostwald")
        compare(mark.font.pixelSize, 40)
        const start = mark.mapToItem(mark.parent, 0, mark.baselineOffset)
        fuzzyCompare(start.x, 100, 0.5)
        fuzzyCompare(start.y, 700, 0.5)
        verify(mark.mapToItem(mark.parent, mark.width, mark.baselineOffset).y < 700)
    }

    // K-15, K-16: the name at the bottom, the field over it, the line on top, as in the PDF.
    function test_the_watermark_lies_under_field_and_text() {
        const view = createTemporaryObject(markedComponent, tc)
        view.reload()
        wait(50)

        const page = view.itemAtIndex(0)
        const mark = findChild(page, "watermark")
        const drawn = Array.from(mark.parent.children)
        const at = item => drawn.indexOf(item)
        verify(at(mark) >= 0)
        verify(at(mark) < at(findChild(page, "box.0")))
        verify(at(findChild(page, "box.0")) < at(findChild(page, "line.0")))
    }

    readonly property var threePages: ({
        fontPt: 12, ascentPt: 10,
        pages: [0, 1, 2].map(() => ({ width: 595, height: 842, texts: [] }))
    })

    QtObject {
        id: threeFake
        function scriptPrintJson() { return JSON.stringify(tc.threePages) }
    }

    Component {
        id: centerComponent
        PrintView { texts: de; controller: threeFake }
    }

    // Every page stands in the middle of the room left of the bar, with or without the bar.
    function test_pages_stand_in_the_middle() {
        for (const size of [{ w: 400, h: 3000 }, { w: 400, h: 500 }]) {
            const view = createTemporaryObject(centerComponent, tc, { width: size.w, height: size.h })
            view.reload()
            wait(100)
            for (let i = 0; i < 2; i++) {
                view.positionViewAtIndex(i, ListView.Beginning)
                const page = view.itemAtIndex(i)
                verify(page)
                const left = page.x
                const right = view.rowWidth - page.x - page.width
                verify(left > 0, "page " + i + " at the left edge, h " + size.h)
                fuzzyCompare(left, right, 1)
            }
        }
    }
}
