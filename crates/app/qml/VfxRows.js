.pragma library

// Keeps a ListModel of checklist rows `{ pid, label }` equal to `wanted` (`[{ id, name }]`) in
// place: rows of points still there stay the same objects (a click on one survives a new
// list), gone ones leave, new ones come in, and the order becomes `wanted`'s.
//
//   rows [A, B, C]   wanted [C, A, D]   →   move C up, keep A, insert D, drop B

function follow(rows, wanted) {
    for (let i = rows.count - 1; i >= 0; i--) {
        if (!wanted.some(p => p.id === rows.get(i).pid)) {
            rows.remove(i)
        }
    }

    wanted.forEach((p, i) => {
        let at = -1
        for (let j = i; j < rows.count; j++) {
            if (rows.get(j).pid === p.id) {
                at = j
                break
            }
        }
        if (at < 0) {
            rows.insert(i, { pid: p.id, label: p.name })
            return
        }

        if (at > i) {
            rows.move(at, i, 1)
        }
        rows.setProperty(i, "label", p.name)
    })
}
