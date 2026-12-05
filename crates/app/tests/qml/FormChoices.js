.pragma library

// The choice lists of the forms as the bridge sends them in `choicesJson` (view.rs): venue, door
// side and hinge, script setup, and the categories of a look. A fake controller returns it.
const json = JSON.stringify({
    venue: ["indoor", "outdoor"],
    doorSide: ["left", "right"],
    hinge: ["start", "end"],
    language: ["de", "en"],
    words: ["local", "international"],
    numbering: ["automatic", "locked"],
    lookCategory: ["costume", "makeup"]
})
