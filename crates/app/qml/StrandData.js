.pragma library

// What the strands and the stamp of a scene (K-43) say in words, for the tooltip and the
// accessible name.

function names(strands) {
    return strands.map(s => s.name).join(", ")
}

// "Stränge: A, B"; empty without strands.
function listed(texts, strands) {
    return strands.length > 0 ? texts.t("strand.listed", { names: names(strands) }) : ""
}

// "Stempel: NEU"; empty without a stamp.
function stamped(texts, stamp) {
    return stamp ? texts.t("stamp.listed", { stamp: stamp }) : ""
}

// "Stränge: A, B · Stempel: NEU"; empty without both.
function tip(texts, strands, stamp) {
    return [listed(texts, strands), stamped(texts, stamp)].filter(s => s !== "").join(" · ")
}
