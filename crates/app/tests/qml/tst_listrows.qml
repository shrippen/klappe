import QtQuick
import QtTest
import "../../qml/ListRows.js" as ListRows

// ListRows: a ListModel follows a new list by key, keeping the rows that stay.
TestCase {
    name: "ListRows"

    ListModel { id: rows }
    SignalSpy { id: changes; target: rows; signalName: "dataChanged" }

    function init() {
        rows.clear()
        changes.clear()
    }

    function list(keys) {
        return keys.map(k => ({ key: k, label: k.toUpperCase() }))
    }

    function shown() {
        const all = []
        for (let i = 0; i < rows.count; i++) {
            all.push(rows.get(i).key + "=" + rows.get(i).label)
        }
        return all
    }

    function test_an_empty_model_takes_the_list() {
        ListRows.follow(rows, list(["a", "b"]))

        compare(shown(), ["a=A", "b=B"])
    }

    // Gone rows leave, new ones come in, the order becomes the list's; the others stay.
    function test_rows_that_stay_are_the_same_objects() {
        ListRows.follow(rows, list(["a", "b", "c"]))
        const a = rows.get(0)
        const c = rows.get(2)

        ListRows.follow(rows, list(["c", "a", "d"]))

        compare(shown(), ["c=C", "a=A", "d=D"])
        verify(rows.get(0) === c)
        verify(rows.get(1) === a)
    }

    function test_only_a_changed_value_is_set() {
        ListRows.follow(rows, list(["a", "b"]))
        const next = list(["a", "b"])
        next[1].label = "Neu"

        ListRows.follow(rows, next)

        compare(shown(), ["a=A", "b=Neu"])
        compare(changes.count, 1)
    }

    function test_an_empty_list_empties_the_model() {
        ListRows.follow(rows, list(["a", "b"]))

        ListRows.follow(rows, [])

        compare(rows.count, 0)
    }
}
