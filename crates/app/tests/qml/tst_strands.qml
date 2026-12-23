import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import "../../qml"

// K-43: strand bars and stamps in the scene list and on the strips, the filter, the scene's menu
// and the dialog that manages the strands.
TestCase {
    id: tc
    name: "Strands"
    width: 600
    height: 700
    when: windowShown
    visible: true

    readonly property var love: ({ id: "l", name: "Liebe", color: "red" })
    readonly property var heirs: ({ id: "e", name: "Erbe", color: "blue" })
    readonly property var all: [love, heirs]
        .concat(["drei", "vier", "fünf"].map((name, i) => ({ id: "x" + i, name: name, color: "green" })))

    readonly property string fixture: JSON.stringify({
        scenes: [
            { id: "a", number: "1", heading: "INT. SAAL", inBook: true, plans: 0, shots: 0,
              strands: [love], stamp: "NEU" },
            { id: "b", number: "2", heading: "EXT. HOF", inBook: true, plans: 0, shots: 0,
              strands: all, stamp: "" }
        ],
        strands: [{ id: "l", name: "Liebe", color: "red", scenes: 2 },
                  { id: "e", name: "Erbe", color: "blue", scenes: 1 }]
    })

    QtObject {
        id: fake
        property string sceneId: "a"
        property string status: ""
        property string projectJson: tc.fixture
        property var edits: []
        property bool refuse: false
        function selectScene(id) { return true }
        function clearStatus() { status = "" }
        function editStrand(json) {
            if (refuse) {
                status = "vergeben"
                return false
            }
            edits.push(JSON.parse(json))
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    TextMetrics {
        id: metrics
        font: KanteStyle.smallFont
    }

    Component {
        id: lineComponent
        StrandLine {}
    }

    Component {
        id: listComponent
        SceneList {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
        }
    }

    Component {
        id: dialogComponent
        StrandDialog {
            texts: de
            controller: fake
            strands: JSON.parse(tc.fixture).strands
        }
    }

    Component {
        id: stripComponent
        ScheduleStrip {
            texts: de
            width: tc.width
            info: ({ kind: "scene", scene: "a", number: "1", place: "SAAL", cast: [], blocked: [],
                     strands: [tc.love], stamp: "NEU" })
        }
    }

    function init() {
        fake.edits = []
        fake.refuse = false
        fake.projectJson = tc.fixture
        fake.status = ""
    }

    Component {
        id: manyComponent
        QtObject {
            property string sceneId: "s0"
            property string status: ""
            property string projectJson: tc.many("")
            function selectScene(id) { return true }
            function editStrand(json) {
                projectJson = tc.many(JSON.parse(json).SetStamp.stamp)
                return true
            }
        }
    }

    // 300 scenes, the stamp on the one numbered 203.
    function many(stamp) {
        const scenes = []
        for (let i = 0; i < 300; i++) {
            scenes.push({ id: "s" + i, number: String(i + 1), heading: "INT. SAAL " + (i + 1), inBook: true,
                          plans: 0, shots: 0, strands: [tc.love], stamp: i === 202 ? stamp : "" })
        }
        return JSON.stringify({ scenes: scenes, strands: [] })
    }

    // Scenes with markers and a length, one per stamp and number of strands, plain or in a section.
    readonly property var stamps: ["NEU", "PRÜFEN", "UMSCHREIBEN", "NOCHMAL GANZ NEU!!"]
    readonly property var longNamed: [{ id: "g", name: "Der lange Schatten der Burg", color: "red" }].concat(tc.all.slice(1))

    function crowded() {
        const scenes = []
        for (const strands of [[tc.love], tc.longNamed]) {
            for (const stamp of tc.stamps) {
                scenes.push({ id: "c" + scenes.length, number: String(scenes.length + 1), heading: "INT. SAAL - TAG",
                              inBook: true, plans: 1, shots: 5, length: "1 3/8", strands: strands, stamp: stamp,
                              line: scenes.length + 2 })
            }
        }
        return scenes
    }

    function sectioned(scenes) {
        return [{ kind: "section", depth: 0, line: 1, text: "Akt I", length: "", key: "1:Akt I" }]
            .concat(scenes.map(s => ({ kind: "scene", depth: 1, line: s.line, text: s.heading, length: s.length })))
    }

    // Where `item` lies in `row`.
    function box(item, row) {
        const at = item.mapToItem(row, 0, 0)
        return { left: at.x, top: at.y, right: at.x + item.width, bottom: at.y + item.height }
    }

    function meet(a, b) {
        return a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 2 && b.top < a.bottom - 2
    }

    function test_the_stamp_leaves_the_strands_their_room_data() {
        const out = []
        for (const width of [288, 252, 216]) {
            for (const tree of [false, true]) {
                out.push({ tag: width + (tree ? " in a section" : ""), width: width, tree: tree })
            }
        }
        return out
    }

    function test_the_stamp_leaves_the_strands_their_room(data) {
        const scenes = crowded()
        fake.projectJson = JSON.stringify({ scenes: scenes, strands: [] })
        const list = createTemporaryObject(listComponent, tc, { width: data.width, height: 2000,
                                                                 outline: data.tree ? sectioned(scenes) : [] })
        wait(100)

        for (const scene of scenes) {
            const item = row(list, scene.id)
            const what = scene.id + " " + scene.stamp + ", " + scene.strands.length + " strands: "
            const first = scene.strands[0]
            const bar = findChild(item, "strandBar." + first.id)
            const name = findChild(item, "strandName." + first.id)
            const stamp = findChild(item, "stamp." + scene.id)
            verify(bar !== null && name !== null, what + "bar and name")
            verify(stamp !== null, what + "stamp")

            // Four grid units of the name, or all of a shorter one.
            metrics.text = first.name
            const least = Math.min(Math.floor(metrics.advanceWidth), Kirigami.Units.gridUnit * 4)
            const shown = name.width - name.leftPadding
            verify(shown >= least - 1, what + "name " + shown + " of " + least)
            verify(box(name, item).right <= item.width + 0.5, what + "name past the row")

            const more = findChild(item, "strandMore")
            for (const other of [name, more.visible ? more : name]) {
                verify(!meet(box(stamp, item), box(other, item)), what + "stamp over " + other.objectName)
            }
            // Beside the strands, at most two fifths of their line.
            if (Math.abs(box(stamp, item).top - box(name, item).top) < name.height / 2) {
                const line = findChild(item, "listRowSubtitle").width
                verify(stamp.width <= line * 0.4 + 0.5, what + "stamp " + stamp.width + " of " + line)
            }
            verify(box(stamp, item).bottom <= item.height + 1, what + "stamp below the row")
        }
        fake.projectJson = tc.fixture
    }

    function test_a_cut_stamp_beside_strands_has_a_tooltip() {
        const scenes = crowded()
        fake.projectJson = JSON.stringify({ scenes: [scenes[3]], strands: [] })
        const list = createTemporaryObject(listComponent, tc, { width: 288 })
        const item = row(list, scenes[3].id)
        wait(100)

        mouseMove(item, 40, 5)
        mouseMove(item, 41, 6)
        tryVerify(() => findChild(item, "strandTip") !== null && findChild(item, "strandTip").shown)
        verify(findChild(item, "strandTip").text.includes("NOCHMAL GANZ NEU!!"))
        mouseMove(tc, tc.width - 2, tc.height - 2)
        fake.projectJson = tc.fixture
    }

    function test_too_little_room_is_never_complete() {
        for (const width of [0, 2, 30]) {
            const line = createTemporaryObject(lineComponent, tc, { width: width, strands: tc.all })
            wait(20)
            verify(!line.complete, "complete at " + width)
            verify(line.fit.cut >= 0)
        }
    }

    function test_a_moved_row_keeps_scroll_and_focus() {
        const controller = createTemporaryObject(manyComponent, tc)
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        const view = findChild(list, "sceneRows")
        view.positionViewAtIndex(20, ListView.Beginning)
        view.forceLayout()
        const focused = view.itemAtIndex(22)
        focused.forceActiveFocus()
        const moved = (from, to) => {
            const project = JSON.parse(controller.projectJson)
            project.scenes.splice(to, 0, project.scenes.splice(from, 1)[0])
            controller.projectJson = JSON.stringify(project)
            view.forceLayout()
            wait(50)
        }
        const top = () => view.itemAt(10, view.contentY + 5).leadingText

        // Another row, from far below to above the view.
        moved(50, 10)
        compare(top(), "21")
        verify(focused.activeFocus, "focus lost")
        compare(focused.leadingText, "23")

        // The focused row itself, one step.
        const at = view.contentY
        moved(23, 24)
        compare(view.contentY, at)
        verify(focused.activeFocus, "focus lost with its row")
        compare(focused.leadingText, "23")
    }

    function test_a_row_filtered_away_hands_the_focus_on() {
        const controller = createTemporaryObject(manyComponent, tc)
        const project = JSON.parse(controller.projectJson)
        for (const i of [3, 4, 5, 6]) {
            project.scenes[i].stamp = "NEU"
        }
        controller.projectJson = JSON.stringify(project)
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        findChild(list, "sceneFilter").text = "neu"
        const menu = findChild(list, "sceneMarkMenu")

        row(list, "s5").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        const sub = findChild(list, "stampMenu")
        sub.popup(tc, 100, 100)
        tryVerify(() => sub.opened)
        // As "no stamp" on the third row.
        project.scenes[5].stamp = ""
        controller.projectJson = JSON.stringify(project)
        sub.close()
        menu.close()
        tryVerify(() => !menu.visible && !sub.visible)

        tryVerify(() => row(list, "s6").activeFocus, 1000, "the neighbour has no focus")
    }

    function test_typing_in_the_filter_keeps_the_focus_there() {
        const list = createTemporaryObject(listComponent, tc)
        const filter = findChild(list, "sceneFilter")
        row(list, "a").forceActiveFocus()
        filter.forceActiveFocus()
        filter.text = "hof"

        wait(50)
        verify(filter.activeFocus)
    }

    function row(list, id) {
        const view = findChild(list, "sceneRows")
        tryVerify(() => findChild(view, "scene." + id) !== null)
        return findChild(view, "scene." + id)
    }

    function cleanup() {
        KanteStyle.kind = KanteStyle.Kind.System
        KanteStyle.preferDark = false
        KanteStyle.preferLight = false
    }

    function test_a_row_names_every_strand_beside_its_bar() {
        const list = createTemporaryObject(listComponent, tc)

        verify(findChild(row(list, "a"), "strandBar.l") !== null)
        compare(findChild(row(list, "a"), "strandName.l").text, "Liebe")
        verify(findChild(row(list, "a"), "strandName.l").visible)
        compare(findChild(row(list, "a"), "stamp.a").text, "NEU")
        // A wide list names all five.
        compare(findChild(row(list, "b"), "strandName.x2").text, "fünf")
    }

    function test_a_narrow_row_counts_the_strands_it_cannot_name() {
        const list = createTemporaryObject(listComponent, tc, { width: 220 })
        const more = () => findChild(row(list, "b"), "strandMore")

        tryVerify(() => more() !== null && more().visible)
        verify(findChild(row(list, "b"), "strandName.l") !== null)
        verify(findChild(row(list, "b"), "strandName.x2") === null)
        compare(more().text, "+" + (5 - namesShown(row(list, "b"))))
    }

    function namesShown(item) {
        return ["l", "e", "x0", "x1", "x2"].filter(id => findChild(item, "strandName." + id) !== null).length
    }

    function test_the_accessible_name_has_every_strand() {
        const list = createTemporaryObject(listComponent, tc, { width: 220 })

        compare(row(list, "b").Accessible.name, "EXT. HOF, Stränge: Liebe, Erbe, drei, vier, fünf")
        verify(row(list, "a").Accessible.description.includes("Stempel: NEU"))
    }

    function test_the_tooltip_only_for_hidden_names_and_the_mouse() {
        const wide = createTemporaryObject(listComponent, tc)
        mouseMove(row(wide, "b"), 40, 5)
        mouseMove(row(wide, "b"), 41, 6)
        verify(findChild(row(wide, "b"), "strandTip") === null)
        wide.destroy()

        const list = createTemporaryObject(listComponent, tc, { width: 220 })
        const narrow = row(list, "b")
        const tip = () => findChild(narrow, "strandTip")
        narrow.forceActiveFocus()
        mouseMove(tc, tc.width - 2, tc.height - 2)
        wait(50)
        verify(tip() === null || !tip().shown, "no tooltip by focus")

        mouseMove(narrow, 40, 5)
        mouseMove(narrow, 41, 6)
        tryVerify(() => tip() !== null && tip().shown)
        verify(tip().text.includes("fünf"))
        mouseMove(tc, tc.width - 2, tc.height - 2)
        tryVerify(() => !tip().shown)
    }

    function test_the_heading_keeps_its_room_in_a_narrow_list() {
        const scenes = JSON.parse(tc.fixture)
        scenes.scenes[0].heading = "INT. SÄNGERSAAL - TAG"
        scenes.scenes[0].stamp = "NOCHMAL GANZ NEU!!"
        fake.projectJson = JSON.stringify(scenes)
        const list = createTemporaryObject(listComponent, tc, { width: 280 })
        const heading = () => findChild(row(list, "a"), "listRowText")

        tryVerify(() => findChild(row(list, "a"), "stamp.a") !== null)
        wait(50)
        verify(heading().width >= heading().implicitWidth - 1,
               "heading cut: " + heading().width + " of " + heading().implicitWidth)
        const stamp = findChild(row(list, "a"), "stamp.a")
        verify(stamp.mapToItem(row(list, "a"), 0, 0).y > heading().mapToItem(row(list, "a"), 0, 0).y + 4)
        fake.projectJson = tc.fixture
    }

    function test_a_cut_stamp_of_a_row_without_strands_has_a_tooltip() {
        const scenes = JSON.parse(tc.fixture)
        scenes.scenes[0].strands = []
        scenes.scenes[0].stamp = "NOCHMAL GANZ NEU!!"
        fake.projectJson = JSON.stringify(scenes)
        const list = createTemporaryObject(listComponent, tc, { width: 220 })
        const narrow = row(list, "a")

        mouseMove(narrow, 40, 5)
        mouseMove(narrow, 41, 6)
        tryVerify(() => findChild(narrow, "strandTip") !== null)
        compare(findChild(narrow, "strandTip").text, "Stempel: NOCHMAL GANZ NEU!!")
        fake.projectJson = tc.fixture
    }

    function test_a_synopsis_keeps_its_line_above_the_strands() {
        const list = createTemporaryObject(listComponent, tc, { outline: [
            { kind: "scene", depth: 0, line: 1, text: "INT. SAAL", length: "" },
            { kind: "synopsis", depth: 0, line: 2, text: "Anna findet den Brief." }
        ] })
        const scenes = JSON.parse(tc.fixture)
        scenes.scenes[0].line = 1
        fake.projectJson = JSON.stringify(scenes)
        const note = () => findChild(row(list, "a"), "listRowSubtitle")
        const name = () => findChild(row(list, "a"), "strandName.l")

        tryVerify(() => name() !== null)
        wait(50)
        verify(note().text.startsWith("Anna findet den Brief."))
        compare(note().lineCount, 2)
        verify(!note().truncated, "the synopsis is cut")
        verify(name().mapToItem(note(), 0, 0).y >= note().height / 2 - 2)
        fake.projectJson = tc.fixture
    }

    function test_the_tick_follows_the_scene_alone() {
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")
        const cases = [["stampMenu", "stamp.1"], ["strandMenu", "strand.e"]]

        for (const [name, entry] of cases) {
            for (let round = 0; round < 2; round++) {
                // The same scene data again, as for a scene without this mark.
                mouseClick(row(list, "a"), 40, 5, Qt.RightButton)
                tryVerify(() => menu.opened)
                const sub = findChild(list, name)
                sub.popup(tc, 100, 100)
                tryVerify(() => sub.opened)
                const item = findChild(list, entry)
                compare(item.checked, false, entry + " before click " + round)
                waitForRendering(item)
                mouseClick(item)
                compare(item.checked, false, entry + " after click " + round)
                sub.close()
                menu.close()
                tryVerify(() => !menu.visible && !sub.visible)
            }
        }
        compare(fake.edits.length, 4)
    }

    function test_the_menu_shows_the_colour_and_offers_done() {
        const list = createTemporaryObject(listComponent, tc)

        const colour = findChild(list, "strandColour.l")
        verify(colour !== null)
        compare(colour.color, KanteStyle.labelColor("red"))
        compare(findChild(list, "stamp.3").text, "FERTIG")
    }

    function test_a_mark_keeps_scroll_and_focus() {
        const controller = createTemporaryObject(manyComponent, tc)
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        const view = findChild(list, "sceneRows")
        view.positionViewAtIndex(200, ListView.Beginning)
        view.forceLayout()
        const focused = view.itemAtIndex(202)
        focused.forceActiveFocus()
        const at = view.contentY

        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        const menu = findChild(list, "sceneMarkMenu")
        tryVerify(() => menu.opened)
        findChild(list, "stamp.0").triggered()
        menu.close()
        tryVerify(() => !menu.visible)
        wait(100)

        compare(view.contentY, at)
        verify(view.itemAtIndex(202) === focused, "the row was made anew")
        compare(focused.stamp, "NEU")
        tryVerify(() => focused.activeFocus)
    }

    function test_a_reused_row_does_not_take_the_focus_along() {
        const controller = createTemporaryObject(manyComponent, tc)
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        const view = findChild(list, "sceneRows")
        view.positionViewAtIndex(0, ListView.Beginning)
        view.forceLayout()
        view.itemAtIndex(2).forceActiveFocus()

        for (let at = 10; at <= 100; at += 10) {
            view.positionViewAtIndex(at, ListView.Beginning)
            view.forceLayout()
        }
        wait(50)
        for (let i = 100; i < 112; i++) {
            verify(!view.itemAtIndex(i).activeFocus, "row " + i + " took the focus")
        }
    }

    function test_the_delete_question_counts_in_words() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.strands = [{ id: "l", name: "Liebe", color: "red", scenes: 1 },
                          { id: "e", name: "Erbe", color: "blue", scenes: 0 }]
        dialog.open()
        tryVerify(() => dialog.opened)
        const question = findChild(dialog, "strandQuestion")
        const said = id => {
            findChild(findChild(dialog.contentItem, "strandRow_" + id), "strandRemove").clicked()
            tryVerify(() => question.opened)
            const text = findChild(question.contentItem, "strandQuestionText").text
            question.close()
            tryVerify(() => !question.visible)
            return text
        }

        compare(said("l"), "„Liebe“ steht in 1 Szene und wird dort entfernt.")
        compare(said("e"), "„Erbe“ steht in keiner Szene.")
        dialog.close()
    }

    function test_the_filter_takes_a_strand_or_stamp() {
        const list = createTemporaryObject(listComponent, tc)
        const rows = findChild(list, "sceneRows")

        findChild(list, "sceneFilter").text = "erbe"
        compare(rows.count, 1)
        compare(row(list, "b").leadingText, "2")

        findChild(list, "sceneFilter").text = "neu"
        compare(rows.count, 1)
        compare(row(list, "a").leadingText, "1")
    }

    function test_the_menu_key_opens_the_menu_of_the_scene() {
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")

        row(list, "a").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        menu.close()
    }

    function test_the_menu_puts_and_takes_strands_and_stamps() {
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")
        mouseClick(row(list, "a"), 40, 5, Qt.RightButton)
        tryVerify(() => menu.opened)

        const liebe = findChild(list, "strand.l")
        verify(liebe.checked)
        liebe.triggered()
        findChild(list, "strand.e").triggered()
        findChild(list, "stamp.1").triggered()
        findChild(list, "stampNone").triggered()

        compare(fake.edits, [
            { RemoveSceneStrand: { scene: "a", strand: "l" } },
            { AddSceneStrand: { scene: "a", strand: "e" } },
            { SetStamp: { scene: "a", stamp: "KÜRZEN" } },
            { SetStamp: { scene: "a", stamp: "" } }
        ])
        menu.close()
    }

    function test_the_dialog_renames_orders_and_asks_before_deleting() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.open()
        tryVerify(() => dialog.opened)
        const first = findChild(dialog.contentItem, "strandRow_l")

        findChild(first, "strandDown").clicked()
        findChild(first, "strandColor").picked(4)
        findChild(first, "strandRemove").clicked()
        const question = findChild(dialog, "strandQuestion")
        tryVerify(() => question.opened)
        verify(findChild(question.contentItem, "strandQuestionText").text.includes("2 Szenen"))
        question.accept()

        compare(fake.edits, [
            { MoveStrand: { id: "l", index: 1 } },
            { EditStrand: { id: "l", name: "Liebe", color: "cyan" } },
            { RemoveStrand: { id: "l" } }
        ])
        dialog.close()
    }

    function test_a_refused_change_is_said_in_the_dialog() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.open()
        tryVerify(() => dialog.opened)
        fake.refuse = true

        const field = findChild(dialog.contentItem, "strandAddField")
        field.text = "Liebe"
        field.accepted()

        compare(findChild(dialog.contentItem, "strandError").text, "vergeben")
        compare(field.text, "Liebe")
        dialog.close()
    }

    function test_a_strip_shows_bars_names_and_stamp() {
        const strip = createTemporaryObject(stripComponent, tc)

        verify(findChild(strip, "strandBar.l") !== null)
        compare(findChild(strip, "strandName.l").text, "Liebe")
        compare(findChild(strip, "stamp").text, "NEU")
        verify(strip.description.includes("Stränge: Liebe"))
    }

    function test_marks_on_a_strip_have_contrast_data() {
        return [{ tag: "dark", dark: true }, { tag: "light", dark: false }]
    }

    // 3:1 for the bars, 4.5:1 for every word, on what lies under them on each strip colour.
    function test_marks_on_a_strip_have_contrast(data) {
        KanteStyle.kind = KanteStyle.Kind.Kante
        KanteStyle.preferDark = data.dark
        KanteStyle.preferLight = !data.dark
        const strip = createTemporaryObject(stripComponent, tc)
        strip.info = Object.assign({}, strip.info, { blocked: [{ name: "Anna", kind: "character" }] })
        const bar = findChild(strip, "strandBar.l")
        const plate = findChild(strip, "strandGround") ?? bar.parent.parent
        const grounds = [plate, findChild(strip, "stamp").parent, findChild(strip, "blocked")]
        const inks = [KanteStyle.textColor, KanteStyle.textColor, KanteStyle.negativeTextColor]

        for (const tone of KanteStyle.strips) {
            const under = i => Qt.tint(KanteStyle.stripColor(tone), grounds[i].color)
            for (const name of KanteStyle.labels) {
                const ratio = KanteStyle.contrastOf(KanteStyle.labelColor(name), under(0))
                verify(ratio >= 3, name + " bar on " + tone + ": " + ratio.toFixed(2))
            }
            inks.forEach((ink, i) => {
                const ratio = KanteStyle.contrastOf(ink, under(i))
                verify(ratio >= 4.5, "word " + i + " on " + tone + ": " + ratio.toFixed(2))
            })
        }
    }
}
