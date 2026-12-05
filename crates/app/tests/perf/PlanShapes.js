.pragma library

// The shapes of the large plan of NF-05 (50 figures, 10 cameras, 300 objects) on a square of
// `setM` metres, shared by the perf tests.
function at(setM, n) {
    return [(n * 37 % 997) / 997 * (setM - 2) + 1, (n * 91 % 991) / 991 * (setM - 2) + 1]
}

// The kinds the display list makes: objects as polygons, figures and marks as circles
// with a caption, ways as polylines, camera views as polygons.
function bigPlan(setM) {
    const shapes = []
    for (let i = 0; i < 300; ++i) {
        const [x, y] = at(setM, i + 2000)
        shapes.push({ kind: "polygon", points: [x, y, x + 1.2, y, x + 1.2, y + 0.8, x, y + 0.8],
                      label: "muted", fill: "tint", key: "object:o" + i })
    }
    for (let i = 0; i < 50; ++i) {
        let way = []
        for (let k = 0; k < 4; ++k) {
            const [x, y] = at(setM, i * 7 + k)
            way.push(x, y)
            shapes.push({ kind: "circle", points: [x, y], radius: 0.22, label: "red",
                          fill: "none", text: String(k + 1), key: "mark:c" + i + ":" + k })
        }
        shapes.push({ kind: "polyline", points: way, label: "red", stroke: "dashed", key: "way:c" + i })
        shapes.push({ kind: "circle", points: way.slice(0, 2), radius: 0.4, label: "red",
                      fill: "solid", text: "F" + i, key: "figure:c" + i })
    }
    for (let i = 0; i < 10; ++i) {
        const [x, y] = at(setM, i + 1000)
        shapes.push({ kind: "polygon", points: [x, y, x + 6, y - 2, x + 6, y + 2],
                      label: "accent", fill: "tint", text: "A", key: "camera:cam" + i })
    }
    return shapes
}
