import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The locations module (K-61) through the real controller: a new location from the form, its
// profile in one undo step, a deleted contact is taken out and undo brings both back, and the
// location goes through the existing way.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    LocationsView {
        id: locations
        width: 1000
        height: 800
        texts: texts
        controller: ctl
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function row(id) {
        return JSON.parse(ctl.projectJson).locations.find(l => l.id === id)
    }

    // The child of `item` called `name`, at any depth.
    function child(item, name) {
        for (const c of item.children) {
            const found = c.objectName === name ? c : child(c, name)
            if (found) {
                return found
            }
        }
        return null
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            // A copy: a change left unsaved would become a backup in `testdata`.
            const copy = StandardPaths.writableLocation(StandardPaths.TempLocation)
                + "/klappe-export-test/drehort-foto-projekt"
            if (!ctl.openProject(copy)) {
                return root.fail("copy did not open")
            }
            const jo = ctl.addPerson("Jo Berg", "unit-management")
            const form = child(locations, "locationProfile")
            locations.creating = true
            child(form, "nameField").text = "Halle 3"
            form.apply()
            const id = locations.locationId
            if (id === "" || !root.row(id)) {
                return root.fail("new location: " + ctl.status)
            }

            child(form, "nameField").text = "Halle 4"
            child(form, "kindBox").currentIndex = 2
            child(form, "addressField").text = "Weg 1"
            child(form, "descriptionField").text = "Laut"
            child(form, "contactBox").currentIndex = form.contacts.indexOf(jo)
            form.apply()
            const saved = root.row(id)
            if (saved.name !== "Halle 4" || saved.kind !== "motive" || saved.address !== "Weg 1"
                    || saved.description !== "Laut" || saved.contact !== jo) {
                return root.fail("profile: " + JSON.stringify(saved))
            }

            if (!ctl.removePerson(jo) || root.row(id).contact !== "") {
                return root.fail("contact stays: " + JSON.stringify(root.row(id)))
            }
            ctl.undo()
            if (root.row(id).contact !== jo) {
                return root.fail("undo must bring the contact back")
            }
            ctl.undo()
            if (root.row(id).name !== "Halle 3" || root.row(id).address !== "") {
                return root.fail("one undo for the profile: " + JSON.stringify(root.row(id)))
            }

            // Photos: two from one call, a damaged file is named, order, delete and undo.
            const testdata = Qt.resolvedUrl("../../../../testdata/")
            const project = testdata + "beispiel.klappe/projekt.toml"
            const hall = ctl.addNamedLocation("Fotohalle")
            const files = [testdata + "skizze.png", testdata + "skizze2.png", project]
                .map(u => u.toString())
            if (ctl.addLocationPhotos(hall, JSON.stringify(files)) || ctl.status.indexOf("projekt.toml") < 0) {
                return root.fail("damaged file not named: " + ctl.status)
            }
            const photos = root.row(hall).photos
            if (photos.length !== 2 || photos[0].indexOf("fotos/") !== 0) {
                return root.fail("photos: " + JSON.stringify(photos))
            }
            ctl.moveLocationPhoto(hall, photos[1], 0)
            ctl.removeLocationPhoto(hall, photos[0])
            if (JSON.stringify(root.row(hall).photos) !== JSON.stringify([photos[1]])) {
                return root.fail("order and delete: " + JSON.stringify(root.row(hall).photos))
            }
            ctl.undo()
            if (JSON.stringify(root.row(hall).photos) !== JSON.stringify([photos[1], photos[0]])) {
                return root.fail("undo of delete: " + JSON.stringify(root.row(hall).photos))
            }
            locations.pick(hall)

            if (!ctl.removeLocation(hall) || root.row(hall)) {
                return root.fail("remove: " + ctl.status)
            }

            Qt.exit(0)
        }
    }
}
