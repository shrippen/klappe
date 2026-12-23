import QtQuick
import QtTest
import "../../qml"

// K-76: the figures over the running time. A click on a block opens its scene, the arrows walk
// the blocks and Enter opens, the block says whether there is a reply, the filter keeps the
// names, and 300 scenes of 60 figures stay a few rows of one drawing each.
TestCase {
    id: tc
    name: "FigureCourse"
    width: 1000
    height: 600
    when: windowShown
    visible: true

    ReportsFake { id: fake }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        ReportsView {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
        }
    }

    Component {
        id: spyComponent
        SignalSpy {}
    }

    // The controller's four scenes, for the tests that change them.
    property var usual

    function initTestCase() {
        usual = fake.course
    }

    function init() {
        fake.calls = []
        fake.course = usual
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        view.pick("verlauf")
        waitForRendering(view)
        return view
    }

    function chartOf(view) {
        return findChild(view, "figureCourse")
    }

    function blocks(view, row) {
        const list = findChild(view, "courseRows")
        tryVerify(() => list.itemAtIndex(row) !== null)
        return findChild(list.itemAtIndex(row), "courseBlocks")
    }

    // The middle of scene `index` of four equal ones.
    function xOf(canvas, index) {
        return canvas.width * (index + 0.5) / 4
    }

    function test_the_report_is_drawn_and_a_click_opens_the_scene() {
        const view = make()
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "sceneRequested" })
        compare(fake.calls, [["figureCourse", "auftritt"]])
        verify(chartOf(view).visible)
        verify(!findChild(view, "reportTables").visible)

        const canvas = blocks(view, 0)
        // Scene 2 is not BOB's: nothing to open.
        mouseClick(canvas, xOf(canvas, 1), canvas.height / 2)
        compare(spy.count, 0)

        mouseClick(canvas, xOf(canvas, 3), canvas.height / 2)
        compare(spy.count, 1)
        compare(spy.signalArguments[0][0], "s4")
        const chosen = findChild(view, "courseChosen").text
        verify(chosen.includes("BOB") && chosen.includes("INT. 4") && chosen.includes(de.t("report.withoutSpeech")), chosen)
    }

    function test_the_keyboard_walks_the_blocks_and_enter_opens() {
        const view = make()
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "sceneRequested" })
        const list = findChild(view, "courseRows")

        list.forceActiveFocus()
        compare(chartOf(view).scene, "s1")
        keyClick(Qt.Key_Right)
        compare(chartOf(view).scene, "s4")
        // The row below: the block nearest in the book.
        keyClick(Qt.Key_Down)
        compare([chartOf(view).figure, chartOf(view).scene], ["anna", "s4"])
        keyClick(Qt.Key_Home)
        keyClick(Qt.Key_Return)
        compare(spy.count, 1)
        compare(spy.signalArguments[0][0], "s2")

        keyClick(Qt.Key_Escape)
        compare(findChild(view, "courseChosen").text, "")
    }

    function test_the_order_is_asked_for_and_saved_with() {
        const view = make()
        fake.calls = []

        view.order = "szenen"
        view.refresh()
        findChild(view, "reportDialog").requestReport("verlauf", view.order)

        compare(fake.calls[0], ["figureCourse", "szenen"])
        compare(findChild(view, "reportDialog").courseOrder, "szenen")
    }

    // Another report and back: the choice meets an empty course, then a full one, without a
    // warning.
    function test_a_chosen_block_leaves_with_the_report() {
        const view = make()
        chartOf(view).figure = "bob"
        chartOf(view).scene = "s4"
        tryCompare(chartOf(view), "chosenMark", 1)
        failOnWarning(/TypeError/)

        view.pick("szenen")
        compare(chartOf(view).chosenMark, -1)
        // And back: the choice is there again.
        view.pick("verlauf")
        compare(chartOf(view).chosenMark, 1)
    }

    function test_one_page_and_one_scene_are_singular() {
        fake.course = ({ scenes: usual.scenes,
                         rows: [{ id: "eve", name: "EVE", pause: "–", marks: [{ scene: 0, speaks: true }] }] })
        const view = make()
        const list = findChild(view, "courseRows")

        list.forceActiveFocus()
        tryVerify(() => list.itemAtIndex(0) !== null)
        verify(list.itemAtIndex(0).Accessible.name.includes("1 Szene,"), list.itemAtIndex(0).Accessible.name)
        verify(findChild(view, "courseChosen").text.includes("1 Seite ·"), findChild(view, "courseChosen").text)
    }

    function test_the_filter_keeps_the_figures_by_name() {
        const view = make()

        findChild(view, "reportFilter").text = "ann"
        compare(chartOf(view).rows.map(r => r.name), ["ANNA"])

        findChild(view, "reportFilter").text = "zzz"
        verify(findChild(view, "courseNoMatch").visible)
    }

    function test_a_long_book_is_a_few_drawings() {
        const scenes = []
        for (let i = 0; i < 300; i++) {
            scenes.push({ id: "s" + i, number: String(i + 1), heading: "INT.", eighths: 3, length: "3/8" })
        }
        const marks = scenes.map((s, i) => ({ scene: i, speaks: i % 2 === 0 }))
        const rows = []
        for (let i = 0; i < 60; i++) {
            rows.push({ id: "f" + i, name: "F" + i, pause: "–", marks: marks })
        }
        fake.course = ({ scenes: scenes, rows: rows })

        const view = make()
        const list = findChild(view, "courseRows")
        tryVerify(() => list.itemAtIndex(0) !== null)
        const made = list.contentItem.children.filter(c => c.objectName === "courseRow").length
        verify(made > 0 && made < 40, made)
    }
}
