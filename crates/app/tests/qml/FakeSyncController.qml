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
    function syncMakeFolder(path) { record("syncMakeFolder", [path]) }
    function syncChoose(path) { record("syncChoose", [path]) }
    function syncResolve(choices) { record("syncResolve", [choices]) }
    function syncConfirm() { record("syncConfirm", []) }
    function syncDiscard() { record("syncDiscard", []) }
    function syncLogout() { record("syncLogout", []) }

    // What the bridge answers a `syncBrowse` with.
    function listing(path, names) {
        syncFolders = JSON.stringify({ path: path, names: names, failed: false })
    }
}
