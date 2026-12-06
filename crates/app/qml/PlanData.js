.pragma library

// The plan a page draws, read from `planJson`. Kante's canvas draws by object identity: a shape
// that is the same object as before costs nothing, a new object is drawn again. So every shape
// whose text did not change is handed back as the object of the last plan; only changed shapes
// are new objects. Example: dragging one chair over 600 shapes makes one new object per step.

// What the last plan held: each shape's text and the objects with that text (two equal grips
// are two objects).
function keeper() {
    return { byText: new Map() }
}

// The plan of `text` (null for none), its shapes reused from `kept`, which then holds this plan.
function read(text, kept) {
    if (!text) {
        kept.byText = new Map()
        return null
    }

    const plan = JSON.parse(text)
    const next = new Map()
    const shapes = plan.shapes || []
    for (let i = 0; i < shapes.length; i++) {
        const key = JSON.stringify(shapes[i])
        const free = kept.byText.get(key)
        if (free && free.length > 0) {
            shapes[i] = free.shift()
        }

        const same = next.get(key)
        if (same) {
            same.push(shapes[i])
        } else {
            next.set(key, [shapes[i]])
        }
    }
    kept.byText = next

    return plan
}
