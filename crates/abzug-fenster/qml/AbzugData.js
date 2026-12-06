.pragma library

// The one place the controller's JSON text is read: the page parses each property once and
// hands the objects down. Empty text is none.
function of(text) {
    return text === "" ? null : JSON.parse(text)
}
