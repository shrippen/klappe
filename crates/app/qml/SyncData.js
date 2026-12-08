.pragma library

// What the sync's properties hold as JSON (`syncConflicts`, `syncHeld`, `syncFolders`),
// parsed, empty for an empty or unreadable text.

// The array of `json`; `[]` for none.
function list(json) {
    try {
        const value = json ? JSON.parse(json) : []
        return Array.isArray(value) ? value : []
    } catch (e) {
        return []
    }
}

// The object of `json`; `null` for none.
function object(json) {
    try {
        return json ? JSON.parse(json) : null
    } catch (e) {
        return null
    }
}
