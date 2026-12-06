import QtQuick

// German/English texts from the Rust catalogue (i18n/*.json). t("key", {name: value}).
QtObject {
    property string source: "{}"
    readonly property var map: JSON.parse(source)

    readonly property var byteUnits: ["unit.b", "unit.kb", "unit.mb", "unit.gb", "unit.tb"]
    readonly property real byteStep: 1000
    // From this size on a number shows no decimal: "120 GB", "12,5 GB", "1,2 TB".
    readonly property real wholeFrom: 100

    function t(key, args) {
        let text = map[key] !== undefined ? map[key] : key
        if (args) {
            for (const name in args) {
                text = text.split("{" + name + "}").join(String(args[name]))
            }
        }
        return text
    }

    // A size in bytes as "1,2 GB" (powers of ten, as on the card's label).
    function bytes(count) {
        let value = Number(count)
        let unit = 0
        while (value >= byteStep && unit < byteUnits.length - 1) {
            value /= byteStep
            unit += 1
        }
        const digits = unit === 0 || value >= wholeFrom ? 0 : 1
        // Number() drops a trailing zero: "50", not "50,0".
        const shown = String(Number(value.toFixed(digits)))
        return shown.replace(".", t("unit.decimal")) + " " + t(byteUnits[unit])
    }

    // Whole seconds as "2 min 5 s".
    function duration(seconds) {
        const total = Math.round(Number(seconds))
        const hours = Math.floor(total / 3600)
        const minutes = Math.floor(total % 3600 / 60)
        if (hours > 0) {
            return t("time.hms", {h: hours, m: minutes})
        }
        if (minutes > 0) {
            return t("time.ms", {m: minutes, s: total % 60})
        }
        return t("time.s", {s: total})
    }
}
