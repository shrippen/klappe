import QtQuick
import QtTest
import "../../qml"

// ShotCommands: the commands of the shot area as palette commands (LH-70, LH-74, LH-76). Copy,
// version, renumber and removing the picture call the controller; new, delete and choosing a
// picture ask the window for the shot area's dialogs. Without a selected shot only new and
// renumber work; a locked window or no project locks them all.
TestCase {
    id: tc
    name: "ShotCommands"
    when: windowShown

    QtObject {
        id: fake
        property bool loaded: true
        property string selectedShot: ""
        property string shotsJson: JSON.stringify([{ id: "s12-1", image: "" }, { id: "s12-2", image: "bilder/a.png" }])
        property var calls: []
        function copyShot(id) { calls.push(["copy", id]); return true }
        function versionShot(id) { calls.push(["version", id]); return true }
        function renumberShots() { calls.push(["renumber"]); return true }
        function setShotImage(id, path) { calls.push(["image", id, path]); return true }
    }
    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: commandsComponent
        ShotCommands {
            texts: de
            controller: fake
        }
    }

    SignalSpy { id: requestSpy; signalName: "requested" }

    function init() {
        fake.loaded = true
        fake.selectedShot = ""
        fake.calls = []
    }

    function make() {
        const commands = createTemporaryObject(commandsComponent, tc)
        verify(commands)
        requestSpy.target = commands
        requestSpy.clear()
        return commands
    }

    function enabled(commands) {
        return commands.actions.filter(a => a.enabled).map(a => a.cmd)
    }

    function test_the_commands_are_listed_under_shot_in_both_languages() {
        const commands = make()

        compare(commands.actions.map(a => a.cmd), ["shot.new", "shot.copy", "shot.delete", "shot.version",
                                                   "shot.renumber", "shot.imagePick", "shot.imageRemove"])
        compare(commands.actions.map(a => a.group), Array(7).fill("shot"))
        compare(commands.newAction.keys, "S")
        for (const key of ["palette.group.shot", "shot.new", "shot.copy", "shot.delete", "shot.version",
                           "shot.renumber", "shot.imagePick", "shot.imageRemove"]) {
            verify(de.t(key) !== key, "de " + key)
            verify(en.t(key) !== key, "en " + key)
        }
    }

    function test_without_a_shot_only_new_and_renumber_work() {
        const commands = make()

        compare(enabled(commands), ["shot.new", "shot.renumber"])
    }

    function test_copy_version_and_renumber_call_the_controller() {
        const commands = make()
        fake.selectedShot = "s12-1"

        commands.copyAction.trigger()
        commands.versionAction.trigger()
        commands.renumberAction.trigger()

        compare(fake.calls, [["copy", "s12-1"], ["version", "s12-1"], ["renumber"]])
        compare(requestSpy.count, 0)
    }

    function test_new_delete_and_picture_ask_the_window() {
        const commands = make()
        fake.selectedShot = "s12-1"

        commands.newAction.trigger()
        commands.deleteAction.trigger()
        commands.imageAction.trigger()

        compare(requestSpy.signalArguments.map(a => a[0]), ["new", "delete", "image"])
        compare(fake.calls, [])
    }

    // LH-74: removing works only for a shot that has a picture.
    function test_the_picture_is_removed_only_when_there_is_one() {
        const commands = make()

        fake.selectedShot = "s12-1"
        verify(commands.imageAction.enabled)
        verify(!commands.imageRemoveAction.enabled)

        fake.selectedShot = "s12-2"
        verify(commands.imageRemoveAction.enabled)
        commands.imageRemoveAction.trigger()

        compare(fake.calls, [["image", "s12-2", ""]])
    }

    function test_a_locked_window_or_no_project_locks_them_all() {
        const commands = make()
        fake.selectedShot = "s12-2"

        commands.locked = true
        compare(enabled(commands), [])

        commands.locked = false
        fake.loaded = false
        compare(enabled(commands), [])
    }

    // No shot list, as without a project: no picture to remove, and the commands stay off.
    function test_an_empty_shot_list_has_no_picture() {
        const commands = make()
        const list = fake.shotsJson
        fake.selectedShot = "s12-2"
        verify(commands.imageRemoveAction.enabled)

        fake.shotsJson = ""
        verify(!commands.imageRemoveAction.enabled)
        verify(commands.imageAction.enabled)

        fake.shotsJson = list
    }
}
