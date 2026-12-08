import QtQuick

// The controller as the sync's pages see it: its properties (bridge.rs, `sync*`) and the calls
// they make, recorded in `calls`.
QtObject {
    property bool loaded: true
    property string title: "Wartburg"
    property string syncState: ""
    property string syncAccount: ""
    property string syncFolder: ""
    property real syncLast: 0
    property string syncConflicts: ""
    property string syncHeld: ""
    property string syncFolders: ""
    property string syncLogin: ""
    property string syncMessage: ""
    property var calls: []

    /// Nextcloud's login page, as the bridge hands it over.
    signal syncBrowserUrl(string url)

    function record(name, args) { calls.push([name].concat(args)); return true }
    function syncNow() { record("syncNow", []) }
    function syncLoginNextcloud(address) { record("syncLoginNextcloud", [address]) }
    function syncLoginCancel() { record("syncLoginCancel", []) }
    function syncLoginServer(address, user, password) { record("syncLoginServer", [address, user, password]) }
    function syncBrowse(path) { record("syncBrowse", [path]) }
    function syncParent(path) { return path.split("/").filter(p => p !== "").slice(0, -1).join("/") }
    function syncMakeFolder(parent, name) {
        record("syncMakeFolder", [parent, name])
        return parent === "" ? name : parent + "/" + name
    }
    function syncChoose(path) { record("syncChoose", [path]) }
    function syncResolve(choices) { record("syncResolve", [choices]) }
    function syncConfirm() { record("syncConfirm", []) }
    function syncDiscard() { record("syncDiscard", []) }
    function syncLogout() { record("syncLogout", []) }

    // What the bridge answers a `syncBrowse` with.
    function listing(path, names) {
        const folders = names.map(n => ({ name: n, path: path === "" ? n : path + "/" + n }))
        syncFolders = JSON.stringify({ path: path, folders: folders, failed: false })
    }
}
