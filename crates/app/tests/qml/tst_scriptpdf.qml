import QtQuick
import QtTest
import QtQuick.Layouts
import "../../qml"

// ScriptPdfDialog (DB-70): asks for paper, scene numbers, head and foot, then for the file;
// the project's paper is the start. The file dialog is the platform's; the tests hand it the
// chosen file with `save`.
TestCase {
    id: tc
    name: "ScriptPdfDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property var calls: []
        // The speakers of the book.
        property var figures: []
        property int sessionRevision: 0
        property int editRevision: 0
        // The lists asked about, in order, and the answer for the changed pages; in an object, so the dialog's binding does not
        // hang on the log.
        readonly property var log: ({ asked: [], changedError: "" })

        function clearStatus() {}
        property var lines: ({})
        function pageLinesJson() {
            return JSON.stringify(Object.assign({
                top_left: "", top_center: "", top_right: "{seite}.", bottom_left: "",
                bottom_center: "", bottom_right: "", first_page: false,
                placeholders: [{ name: "title", token: "{titel}" }, { name: "page", token: "{seite}" }]
            }, lines))
        }
        function setPageLines(json) {
            calls.push(["setPageLines", JSON.parse(json)])
            return true
        }
        function scriptFile(extension) { return "file:///work/Wartburg." + extension }
        function exportScript(paper, numbers, revisions, scope, selection, path) {
            calls.push(["exportScript", paper, numbers, revisions, scope, selection, path])
            return true
        }
        // The book has scenes 1 to 9 only.
        // On Letter it has a page 2.
        function printPartError(scope, selection, paper) {
            log.asked.push(selection)
            if (scope === "changed") {
                return log.changedError
            }
            if (scope === "pages") {
                return selection === "2" && paper !== "letter" ? "Nicht im Buch: 2" : ""
            }
            return scope === "scenes" && !/^[1-9]$/.test(selection) ? "Nicht im Buch: " + selection : ""
        }
        function sidesFigures() {
            return JSON.stringify(figures)
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptPdfDialog {
            texts: de
            controller: fake
            papers: [{ id: "a4", label: "A4" }, { id: "letter", label: "Letter" }]
            projectPaper: "letter"
            versions: 1
        }
    }

    function init() {
        fake.calls = []
        fake.lines = ({})
        fake.log.asked = []
        fake.log.changedError = ""
        fake.figures = [{ name: "Anna", replies: 4 }, { name: "Bert", replies: 2 }]
    }

    function make() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        verify(dialog)
        return dialog
    }

    function test_it_asks_before_it_writes_and_starts_from_the_projects_paper() {
        const dialog = make()

        dialog.request()
        tryCompare(dialog, "opened", true)

        compare(dialog.title, "Drehbuch ausgeben")
        compare(findChild(dialog.contentItem, "paper").currentIndex, 1)
        verify(findChild(dialog.contentItem, "numbers").checked)
        compare(findChild(dialog.contentItem, "top_right").text, "{seite}.")
        verify(!findChild(dialog.contentItem, "firstPage").checked)
        compare(fake.calls, [])
    }

    function test_the_choices_go_to_the_controller_with_the_file() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "paper").activated(0)
        dialog.numbers = false
        dialog.revisions = false
        dialog.save("file:///work/Mein Drehbuch.pdf")

        compare(fake.calls, [["exportScript", "a4", "hidden", "off", "book", "", "file:///work/Mein Drehbuch.pdf"]])
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        const dialog = make()

        compare(dialog.suggestion(), "file:///work/Wartburg.pdf")
        dialog.save("file:///elsewhere/x.pdf")

        compare(dialog.suggestion(), "file:///work/Wartburg.pdf")
    }

    // Cancelling the file dialog writes nothing.
    function test_cancelling_writes_nothing() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)

        dialog.close()

        compare(fake.calls, [])
    }

    // DB-41: the switch is for a project with a locked version, on by default; without one
    // nothing is marked, whatever the switch was.
    function test_revisions_are_asked_only_with_a_locked_version() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const marks = findChild(dialog.contentItem, "revisions")
        verify(marks.visible)
        verify(marks.checked)

        dialog.save("file:///work/A.pdf")
        compare(fake.calls[0][3], "on")

        dialog.versions = 0
        verify(!marks.visible)
        dialog.save("file:///work/B.pdf")
        compare(fake.calls[1][3], "off")
    }

    // Choosing another paper and cancelling must not leave it as the start of the next opening.
    function test_the_paper_starts_from_the_projects_again() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const paper = findChild(dialog.contentItem, "paper")

        paper.select(0)
        compare(dialog.paper, "a4")
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.request()
        tryCompare(dialog, "opened", true)
        compare(dialog.paper, "letter")
        compare(paper.currentIndex, 1)
    }

    // K-12: a list the book lacks is told at the field and blocks the output; a good one goes on.
    function test_a_scene_list_is_checked_and_sent() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const field = findChild(dialog.contentItem, "selection")
        verify(!field.visible)

        findChild(dialog.contentItem, "scope").activated(1)
        verify(field.visible)
        compare(dialog.acceptEnabled, false)

        dialog.selection = "12"
        compare(dialog.acceptEnabled, false)
        verify(findChild(dialog.contentItem, "partError").visible)
        compare(findChild(dialog.contentItem, "partError").text, "Nicht im Buch: 12")

        dialog.selection = "3"
        compare(dialog.acceptEnabled, true)
        dialog.save("file:///work/S.pdf")
        compare(fake.calls[0].slice(4), ["scenes", "3", "file:///work/S.pdf"])
    }

    function test_sides_offer_the_figures_of_the_book() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "scope").activated(3)

        compare(findChild(dialog.contentItem, "figure").count, 2)
        compare(dialog.selection, "Anna")
        compare(dialog.acceptEnabled, true)
    }

    // Back to the sides after another scope: the box shows the character that is printed.
    function test_the_box_shows_the_character_printed() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const scope = findChild(dialog.contentItem, "scope")
        const figure = findChild(dialog.contentItem, "figure")

        scope.activated(3)
        figure.currentIndex = 1
        figure.activated(1)
        compare(dialog.selection, "Bert")
        scope.activated(2)
        scope.activated(3)

        compare(dialog.figures[figure.currentIndex].name, dialog.selection)
    }

    // The pages depend on the paper: another one asks again.
    function test_the_paper_asks_again() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "scope").activated(2)
        dialog.selection = "2"
        compare(dialog.acceptEnabled, true)

        dialog.paper = "a4"

        compare(dialog.acceptEnabled, false)
    }

    // K-38: what was changed goes to the project before the file is written.
    function test_changed_lines_are_kept_with_the_output() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const field = findChild(dialog.contentItem, "bottom_left")

        field.text = "Entwurf"
        findChild(dialog.contentItem, "firstPage").toggle()
        findChild(dialog.contentItem, "firstPage").toggled()
        dialog.save("file:///work/K.pdf")

        compare(fake.calls[0][0], "setPageLines")
        compare(fake.calls[0][1].bottom_left, "Entwurf")
        compare(fake.calls[0][1].top_right, "{seite}.")
        compare(fake.calls[0][1].first_page, true)
        compare(fake.calls[1][0], "exportScript")
    }

    // The menu inserts where the cursor stands, in place of a selection.
    function test_a_placeholder_goes_in_at_the_cursor() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const form = findChild(dialog.contentItem, "pageLines")
        const field = findChild(form, "top_left")
        const button = findChild(form, "top_left_insert")
        compare(field.Accessible.name, "Kopfzeile Links")
        compare(button.Accessible.name, "Platzhalter einfügen: Kopfzeile Links")
        field.text = "ab"
        field.cursorPosition = 1

        button.clicked()
        const menu = findChild(form, "placeholders")
        tryCompare(menu, "opened", true)
        menu.itemAt(0).triggered()

        compare(field.text, "a{titel}b")
        field.select(0, 1)
        menu.itemAt(1).triggered()
        compare(field.text, "{seite}{titel}b")
        compare(form.draft.top_left, field.text)
        menu.close()
    }

    // Another opening shows the project's lines, not what was typed and cancelled.
    function test_the_lines_start_from_the_projects_again() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const field = findChild(dialog.contentItem, "top_left")
        field.text = "weg"
        dialog.close()
        tryCompare(dialog, "opened", false)

        fake.lines = ({ top_left: "neu" })
        dialog.request()

        compare(field.text, "neu")
        verify(!findChild(dialog.contentItem, "pageLines").edited)
    }

    // A narrow form puts the fields under each other.
    function test_a_narrow_form_stacks_the_fields() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        const form = findChild(dialog.contentItem, "pageLines")
        const left = findChild(form, "top_left")
        const center = findChild(form, "top_center")
        const x = item => item.mapToItem(form, 0, 0)
        tryVerify(() => x(center).x > x(left).x)

        form.Layout.maximumWidth = form.narrowWidth - 1

        tryVerify(() => x(center).y > x(left).y)
    }

    // Sides print neither the header line nor the revision marks, so they are not asked.
    function test_sides_ask_only_what_they_print() {
        const dialog = make()
        dialog.versions = 1
        dialog.request()
        tryCompare(dialog, "opened", true)
        const shown = name => findChild(dialog.contentItem, name).visible
        verify(shown("pageLines") && shown("revisions"))

        findChild(dialog.contentItem, "scope").activated(3)

        verify(shown("numbers"))
        verify(!shown("pageLines"))
        verify(!shown("revisions"))
    }

    // Without a locked version the changed pages are refused with the reason.
    function test_changed_pages_need_a_locked_version() {
        const dialog = make()
        dialog.versions = 0
        dialog.request()
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "scope").activated(4)

        compare(dialog.acceptEnabled, false)
        compare(findChild(dialog.contentItem, "partError").text, "Es gibt noch keine gesperrte Fassung.")

        dialog.versions = 1
        compare(dialog.acceptEnabled, true)
        dialog.save("file:///work/G.pdf")
        compare(fake.calls[0].slice(4, 6), ["changed", ""])
    }

    function test_sides_without_a_figure_say_why() {
        fake.figures = []
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "scope").activated(3)

        compare(dialog.acceptEnabled, false)
        const hint = findChild(dialog.contentItem, "partError")
        verify(hint.visible)
        compare(hint.text, "Keine Repliken im Buch")
    }

    // The controller refuses in the dialog, before a file is asked for.
    function test_changed_pages_are_checked_in_the_dialog() {
        fake.log.changedError = "Keine Seite ist geändert seit der gesperrten Fassung."
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "scope").activated(4)

        compare(dialog.acceptEnabled, false)
        compare(findChild(dialog.contentItem, "partError").text, fake.log.changedError)
    }

    // Another program may change the book while the dialog is open.
    function test_a_changed_book_is_checked_again() {
        fake.log.changedError = "Keine Seite ist geändert seit der gesperrten Fassung."
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "scope").activated(4)
        compare(dialog.acceptEnabled, false)

        fake.log.changedError = ""
        fake.editRevision++

        compare(dialog.acceptEnabled, true)
    }

    // The dialog lives as long as the window: closed, or while only the playhead moves, it must
    // not lay the book out.
    function test_only_an_edit_seen_open_is_checked() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "scope").activated(4)
        fake.log.asked = []

        fake.sessionRevision++
        compare(fake.log.asked.length, 0)

        dialog.close()
        tryCompare(dialog, "visible", false)
        fake.editRevision++
        compare(fake.log.asked.length, 0)
    }

    function test_the_figures_follow_the_book() {
        fake.figures = []
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "scope").activated(3)
        const box = findChild(dialog.contentItem, "figure")

        fake.figures = [{ name: "Anna", replies: 4 }, { name: "Bert", replies: 2 }]
        fake.editRevision++
        compare(dialog.selection, "Anna")
        compare(dialog.acceptEnabled, true)

        // The one chosen stays, at its new place.
        box.activated(1)
        fake.figures = [{ name: "Bert", replies: 5 }, { name: "Anna", replies: 4 }]
        fake.editRevision++
        compare(dialog.selection, "Bert")
        compare(box.currentIndex, 0)
    }

    // A check lays out the whole book: not one per key.
    function test_a_typed_list_is_checked_after_a_pause() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "scope").activated(1)
        const field = findChild(dialog.contentItem, "selection")
        fake.log.asked = []

        for (const text of ["1", "1,", "1, 2"]) {
            field.text = text
            field.textEdited()
            compare(dialog.acceptEnabled, false)
        }
        compare(fake.log.asked, [])

        tryVerify(() => fake.log.asked.length > 0)
        compare(fake.log.asked, ["1, 2"])
    }
}
