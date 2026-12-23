import QtQml

// D-81: what the print dialog has chosen. It lives as long as the window; paper, head and
// foot are the project's and start from there. `request` words it for the controller's
// preview and output alike.
QtObject {
    id: choices

    property string paper: "a4"
    /// `book`, `scenes`, `pages`, `sides`, `changed`; `selection` is the list of numbers or
    /// the character of the sides.
    property string scope: "book"
    property string selection: ""

    /// The switches, one row each: `key` is the field of the request.
    readonly property var switches: [
        { key: "numbers", label: "script.sceneNumbers", initially: true },
        { key: "revisions", label: "script.revisions", initially: true },
        { key: "strip", label: "script.revisionStrip", initially: false }
    ]
    /// Those turned, by key.
    property var turned: ({})
    /// Why the colour strip cannot be had (K-52), else "": it is off then, the choice kept.
    property string stripBlocked: ""

    /// The highlighted figures in the order chosen: it gives each its colour.
    property var highlight: []

    property bool watermarked: false
    /// The team as `recipientList` has it.
    property var team: []
    /// The names ticked in the team, and those typed besides, comma separated.
    property var ticked: []
    property string others: ""
    /// Whose names go on the pages, the ticked ones first, in the list's order.
    readonly property var names: watermarked
        ? team.filter(r => ticked.includes(r.name)).map(r => r.name)
              .concat(others.split(/[,;]/).map(n => n.trim()).filter(n => n !== ""))
        : []

    function isBlocked(key) {
        return key === "strip" && stripBlocked !== ""
    }

    function isOn(key) {
        if (isBlocked(key)) {
            return false
        }
        return turned[key] !== undefined ? turned[key] : switches.find(s => s.key === key).initially
    }

    function turn(key, on) {
        turned = Object.assign({}, turned, { [key]: on })
    }

    // `list` with `name` added or taken out.
    function listed(list, name, on) {
        const others = list.filter(n => n !== name)
        return on ? others.concat([name]) : others
    }

    /// `lines`: head and foot as typed, null for the project's.
    function request(lines) {
        const wanted = {
            paper: paper, scope: scope, selection: selection,
            highlight: highlight, recipients: names, lines: lines
        }
        for (const s of switches) {
            wanted[s.key] = isOn(s.key)
        }
        return JSON.stringify(wanted)
    }
}
