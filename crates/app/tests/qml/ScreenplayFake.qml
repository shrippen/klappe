import QtQuick
import "ScriptStub.js" as Stub

// The controller as the ScreenplayView tests need it (tst_screenplayview.qml,
// tst_screenplaysearch.qml); each test sets the text and the scenes in `init`.
QtObject {
    property string scriptText: ""
    property string sceneId: ""
    property string projectJson: "{}"
    property var selected: []
    property var edits: []
    function selectScene(id) {
        selected.push(id)
        sceneId = id
        return true
    }
    function editScript(text) {
        edits.push(text)
        scriptText = text
    }
    property int layouts: 0
    function paginateScript() { layouts += 1 }
    // The last layout: page 2 starts at the text's line 6 (the second heading); two pages.
    property var pages: ({ pages: 2, breaks: [{ page: 2, label: "2", line: 6 }],
                           scenes: [{ line: 2, page: 1 }, { line: 6, page: 2 }] })
    function scriptBreaksJson() { return JSON.stringify(pages) }
    function scriptOutlineJson() { return "[]" }
    signal projectOpened()
    function refoldOutline(keys) { return keys }
    // The projection of the text: no emphasis, the shown text is the source (ScriptStub.js).
    function scriptShownJson(source) { return Stub.shown(source) }
    function scriptEditJson(source, change) { return Stub.edit(source, change) }
    function scriptReplaceJson(source, line, from, endLine, to, text) {
        return Stub.replace(source, line, from, endLine, to, text)
    }
    function versionsJson() { return JSON.stringify({ versions: [], next: null }) }
    function revisionJson() { return "[]" }
    // A heading's line is "h", every other line "a": enough to see the kinds arrive.
    function scriptCorrect(text, at, typed) {
        return ""
    }

    function scriptKinds(text) {
        return text.split("\n").map(l => l.startsWith("INT.") || l.startsWith("EXT.") ? "h" : "a").join("")
    }
    property int prints: 0
    property string printLine: "INT. SAAL - TAG"
    // One page: a heading in bold where the PDF puts it.
    function scriptPrintJson() {
        prints += 1
        return JSON.stringify({ fontPt: 12, ascentPt: 10, pages: [
            { width: 595, height: 842, texts: [{ x: 108, y: 82, bold: true, text: printLine }] }
        ] })
    }
    // The element flow is the real controller's (tests/controller/script_flow.qml).
    property int enters: 0
    function enterStep(line, col, kind, below) {
        enters += 1
        return JSON.stringify({ step: "break" })
    }
    function tabStep(line, kind) { return "" }
    function typedCaps(text, at, pending) { return "" }
    // The title is the text's first line after "Title: ", if there is one.
    function titleFields(text) { return JSON.stringify({ "Title": text.startsWith("Title: ") ? text.split("\n")[0].slice(7) : "", "Credit": "", "Author": "", "Source": "", "Draft date": "", "Contact": "" }) }
    function scriptSuggest(text, line, kind, pending) { return "" }
    // Search (DB-07) by a plain `indexOf` without case; the rules are `script/`'s, tested there.
    // A speaker keeps the hits below their cue: the last line in capitals above the hit.
    function cueAt(text, at) {
        const lines = text.slice(0, at).split("\n")
        return lines.reverse().find(l => l !== "" && l === l.toUpperCase()) || ""
    }
    // A line is a heading when it starts like one, else action; the real kinds are `script/`'s.
    function kindAt(text, at) {
        const line = text.slice(0, at).split("\n").pop() + text.slice(at).split("\n")[0]
        return /^(INT|EXT)\./.test(line) ? "heading" : "action"
    }
    // The session's rules, as far as the tests need them.
    function sameFigureName(a, b) { return a.trim().toUpperCase() === b.trim().toUpperCase() }
    function scriptSpeakers(text) {
        return JSON.stringify(speakers)
    }
    property var speakers: []
    function searchKindList() {
        return JSON.stringify(["heading", "action"].map(n => ({ name: n, key: "search.kind." + n })))
    }
    function findInScript(text, find, matching, speaker, kind) {
        const hits = []
        const low = text.toLowerCase(), key = find.toLowerCase()
        for (let at = low.indexOf(key); at >= 0; at = low.indexOf(key, at + key.length)) {
            if ((speaker === "" || cueAt(text, at) === speaker) && (kind === "" || kindAt(text, at) === kind)) {
                hits.push([at, at + key.length])
            }
        }
        return JSON.stringify(hits)
    }
    function replaceInScript(text, find, matching, speaker, kind, replacement, index) {
        const hits = JSON.parse(findInScript(text, find, matching, speaker, kind))
        const chosen = index < 0 ? hits : hits.slice(index, index + 1)
        if (chosen.length === 0) {
            return ""
        }
        const from = chosen[0][0], to = chosen[chosen.length - 1][1]
        let out = "", at = from
        chosen.forEach(h => { out += text.slice(at, h[0]) + replacement; at = h[1] })
        return JSON.stringify({ from: from, to: to, text: out })
    }
    // "Hits as report" (K-81): what was asked for, as `[find, matching, speaker, kind, format, url]`.
    property var hitReports: []
    function reportFile(report) { return "file:///reports/" + report + ".pdf" }
    function exportHits(find, matching, speaker, kind, format, url) {
        hitReports.push([find, matching, speaker, kind, format, url])
        return true
    }
    function scriptLint(text) { return "[]" }
    // Go to (K-48): the answers of the session by input; the rules are `services/`'s.
    property var gotoAnswers: ({})
    property var gotoAsked: []
    function scriptGoto(input) {
        gotoAsked.push(input)
        const idle = { found: false, text: "", line: 0, page: 0 }
        const refused = { found: false, text: "no " + input, line: 0, page: 0 }

        return JSON.stringify(gotoAnswers[input] || (input === "" ? idle : refused))
    }
    function scriptLooks() {
        return JSON.stringify({ columns: 60, looks: {
            "h": { kind: "heading", x: 0, width: 60, align: "left" },
            "a": { kind: "action", x: 0, width: 60, align: "left" },
            "c": { kind: "character", x: 22, width: 38, align: "left" },
            "r": { kind: "transition", x: 0, width: 60, align: "right" },
            "n": { kind: "note" }
        }, letters: { blank: " ", heading: "h", action: "a", character: "c" } })
    }
}
