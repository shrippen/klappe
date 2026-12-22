.pragma library

// The choice lists of the forms as the bridge sends them in `choicesJson` (view.rs): venue, door
// side and hinge, script setup, the categories of a look, a role's size and gender, the kind of
// a location, and the set data's optics, field levels and kinds. A fake controller returns it.
const json = JSON.stringify({
    venue: ["indoor", "outdoor"],
    doorSide: ["left", "right"],
    hinge: ["start", "end"],
    language: ["de", "en"],
    words: ["local", "international"],
    numbering: ["automatic", "locked"],
    lookCategory: ["costume", "makeup"],
    roleSize: ["lead", "supporting", "minor", "extra"],
    gender: ["female", "male", "diverse"],
    locationKind: ["studio", "motive"],
    optics: ["spherical", "anamorphic_133", "anamorphic_2", "custom_squeeze"],
    fieldLevel: ["day", "take", "new_setup", "splat"],
    fieldKind: ["check", "yes_no", "text", "number", "lens", "filter", "time"]
})
