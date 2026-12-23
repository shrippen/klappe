.pragma library

// The rows of the schedule's two lists, made from `scheduleJson`, and the arithmetic of a move.
// A row is `{ key, kind, day, at, payload }`: `day` is "" for a scene on no day, `payload` the
// JSON of what the row shows.

function row(key, kind, day, at, data) {
    return { key: key, kind: kind, day: day, at: at, payload: JSON.stringify(data) }
}

// A free line has no id: it is known by its day and its count there.
function stripKey(strip, day, notes) {
    return strip.kind === "scene" ? "scene:" + strip.scene : strip.kind + ":" + day + ":" + notes
}

// Each day's head, its strips and, without any, a row to drop on.
function dayRows(view) {
    const rows = []
    for (const [n, day] of (view ? view.days : []).entries()) {
        const head = Object.assign({ n: n + 1 }, day)
        delete head.strips
        rows.push(row("day:" + day.id, "day", day.id, n, head))

        let notes = 0
        for (const [at, strip] of day.strips.entries()) {
            notes += strip.kind === "scene" ? 0 : 1
            rows.push(row(stripKey(strip, day.id, notes), strip.kind, day.id, at, strip))
        }
        if (day.strips.length === 0) {
            rows.push(row("empty:" + day.id, "empty", day.id, 0, {}))
        }
    }
    return rows
}

// The scenes on no day.
function openRows(view) {
    return (view ? view.unscheduled : []).map((strip, at) => row("scene:" + strip.scene, "scene", "", at, strip))
}

// Every scene in book order with the name of its day, `onNoDay` for none.
function bookRows(texts, view) {
    if (!view) {
        return []
    }
    const found = {}
    for (const day of view.days) {
        const date = day.kind === "shoot" ? dateText(texts, day.date) : ""
        const name = [dayName(texts, day), date].filter(s => s !== "").join(" · ")
        for (const strip of day.strips) {
            if (strip.kind === "scene") {
                found[strip.scene] = { day: day.id, strip: strip, name: name }
            }
        }
    }
    for (const strip of view.unscheduled) {
        found[strip.scene] = { day: "", strip: strip, name: texts.t("schedule.onNoDay") }
    }
    return (view.book || []).filter(id => found[id]).map((id, at) =>
        row("scene:" + id, "scene", found[id].day, at, Object.assign({ dayName: found[id].name }, found[id].strip)))
}

// Where a strip dropped before the `insert`th one stands afterwards: the edit counts without
// the moved strip, so below its own place in its own day it is one less.
function landing(source, day, insert) {
    return source.day === day && insert > source.at ? insert - 1 : insert
}

// The days of the month `month` (1 to 12) that one of `times` covers.
function daysOf(times, year, month) {
    const pad = n => String(n).padStart(2, "0")
    const days = []
    for (let day = 1; day <= new Date(year, month, 0).getDate(); day++) {
        const iso = year + "-" + pad(month) + "-" + pad(day)
        if (times.some(t => t.from <= iso && iso <= t.to)) {
            days.push(day)
        }
    }
    return days
}

// `HH:MM` of a time field; null while it is empty.
function clock(hour, minute) {
    const pad = n => String(n).padStart(2, "0")
    return hour < 0 || minute < 0 ? null : pad(hour) + ":" + pad(minute)
}

// The hour and minute of `HH:MM`, both -1 without.
function clockParts(text) {
    return text ? text.split(":").map(Number) : [-1, -1]
}

// `10:00–12:00` of an entry or a clash with hours; empty for whole days.
function hoursText(texts, time) {
    return time.start ? texts.t("blocked.hours", { start: time.start, end: time.end }) : ""
}

// The blocked of a strip or day as one line: "Villa: Führung · Jo: nicht verfügbar (10:00–12:00)".
// A person has no title here (D-74).
function blockedText(texts, rows) {
    return (rows || []).map(row => {
        const reason = row.kind === "location" && row.title ? row.title : texts.t("blocked.unavailable")
        const text = row.name + ": " + reason
        const hours = hoursText(texts, row)
        return hours ? text + " (" + hours + ")" : text
    }).join(" · ")
}

// `Drehtag 3`, or what a day without shooting is, with its date if it has one.
function dayName(texts, day) {
    if (!day) {
        return ""
    }
    if (day.number) {
        return texts.t("schedule.day", { n: day.number })
    }
    const name = texts.t("schedule.kind." + day.kind)
    return day.date ? name + " " + dateText(texts, day.date) : name
}

// `2027-03-15` in the surface's language; empty without.
function dateText(texts, date) {
    if (!date) {
        return ""
    }
    const [year, month, of] = date.split("-").map(Number)
    return Qt.formatDate(new Date(year, month - 1, of), texts.t("version.dateFormat"))
}

// A kept line as a menu names it: "Umbau · Licht · 0:45".
function templateName(texts, line) {
    if (!line) {
        return ""
    }
    return [texts.t("schedule." + line.kind), line.note, line.duration].filter(s => s !== "").join(" · ")
}
