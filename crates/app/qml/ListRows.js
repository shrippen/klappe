.pragma library

// Keeps a ListModel equal to `wanted` (`[{ key, ... }]`) in place: a row of a key still there
// takes the new values and stays the same object, so a click on one of its controls survives
// the new list every change makes, and a list keeps its place. Gone rows leave, new ones come
// in, the order becomes `wanted`'s. Values must be strings, numbers or booleans: a list becomes
// a model of its own.
//
//   rows [A, B, C]   wanted [C, A, D]   →   drop B, move C up, keep A, insert D

function follow(model, wanted) {
    const keys = new Set(wanted.map(w => w.key))
    for (let i = model.count - 1; i >= 0; i--) {
        if (!keys.has(model.get(i).key)) {
            model.remove(i)
        }
    }

    wanted.forEach((next, i) => {
        let from = i
        while (from < model.count && model.get(from).key !== next.key) {
            from++
        }
        if (from >= model.count) {
            model.insert(i, next)
            return
        }
        if (from !== i) {
            model.move(from, i, 1)
        }

        // Only what changed: a binding on an unchanged value does not run again.
        for (const name in next) {
            if (model.get(i)[name] !== next[name]) {
                model.setProperty(i, name, next[name])
            }
        }
    })
}
