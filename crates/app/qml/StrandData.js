.pragma library

// What the strands and the stamp of a scene (K-43) say in words: the names always go with the
// colours, in the tooltip and the accessible name.

// A row draws this many bars; the tooltip says the rest as "+n".
const MAX_BARS = 4

function names(strands) {
    return strands.map(s => s.name).join(", ")
}

// "Stränge: A, B, C, D, +1: E · Stempel: NEU"; empty without both.
function tip(texts, strands, stamp) {
    const all = []
    if (strands.length > 0) {
        const shown = names(strands.slice(0, MAX_BARS))
        const rest = strands.slice(MAX_BARS)
        const more = rest.length > 0
            ? ", " + texts.t("strand.more", { count: rest.length, names: names(rest) }) : ""
        all.push(texts.t("strand.listed", { names: shown + more }))
    }
    if (stamp) {
        all.push(texts.t("stamp.listed", { stamp: stamp }))
    }
    return all.join(" · ")
}

// The same for a screen reader: every name, no "+n".
function spoken(texts, strands, stamp) {
    const all = []
    if (strands.length > 0) {
        all.push(texts.t("strand.listed", { names: names(strands) }))
    }
    if (stamp) {
        all.push(texts.t("stamp.listed", { stamp: stamp }))
    }
    return all.join(", ")
}
