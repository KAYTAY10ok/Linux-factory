// Linux Factory — calendar widget: the month, or this week in a strip.
import QtQuick
import Quickshell

Card {
    id: root
    property string layout: "month"
    property string firstDay: "monday"
    property bool header: true
    property bool weekends: true
    property bool weekNumbers: false

    SystemClock { id: clock; precision: SystemClock.Minutes }
    readonly property date now: clock.date
    readonly property int start: firstDay === "sunday" ? 0 : 1
    readonly property int columns: weekNumbers ? 8 : 7
    // ISO week number of a date.
    function week(d) {
        const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
        const day = t.getUTCDay() || 7;
        t.setUTCDate(t.getUTCDate() + 4 - day);
        const y0 = new Date(Date.UTC(t.getUTCFullYear(), 0, 1));
        return Math.ceil(((t - y0) / 86400000 + 1) / 7);
    }
    // Cells, row by row: { text, kind: "head" | "week" | "day" | "empty", weekend, today }.
    readonly property var cells: {
        const y = now.getFullYear(), m = now.getMonth();
        const names = Theme.lang === "fr" ? ["D", "L", "M", "M", "J", "V", "S"] : ["S", "M", "T", "W", "T", "F", "S"];
        const out = [];
        if (weekNumbers) out.push({ text: "", kind: "head" });
        for (let i = 0; i < 7; i++) {
            const wd = (start + i) % 7;
            out.push({ text: names[wd], kind: "head", weekend: wd === 0 || wd === 6 });
        }
        const offset = (new Date(y, m, 1).getDay() - start + 7) % 7;
        const count = new Date(y, m + 1, 0).getDate();
        let col = 0;
        const newRow = d => { if (weekNumbers) out.push({ text: String(week(new Date(y, m, d))), kind: "week" }); };
        newRow(1);
        for (let i = 0; i < offset; i++, col++) out.push({ text: "", kind: "empty" });
        for (let d = 1; d <= count; d++, col++) {
            if (col === 7) { col = 0; newRow(d); }
            const wd = new Date(y, m, d).getDay();
            out.push({ text: String(d), kind: "day", weekend: wd === 0 || wd === 6, today: d === now.getDate() });
        }
        return out;
    }

    // This week's days: { name, day, weekend, today }.
    readonly property var weekDays: {
        const out = [];
        const d = new Date(now.getFullYear(), now.getMonth(), now.getDate());
        d.setDate(d.getDate() - (d.getDay() - start + 7) % 7);
        for (let i = 0; i < 7; i++) {
            out.push({
                name: d.toLocaleDateString(Theme.locale, "ddd").replace(/\.$/, ""),
                day: d.getDate(),
                weekend: d.getDay() === 0 || d.getDay() === 6,
                today: d.getDate() === now.getDate() && d.getMonth() === now.getMonth()
            });
            d.setDate(d.getDate() + 1);
        }
        return out;
    }

    Column {
        visible: root.layout === "week"
        anchors.fill: parent
        spacing: 6
        Text {
            id: weekHead
            visible: root.header
            width: parent.width
            elide: Text.ElideRight
            text: root.now.toLocaleDateString(Theme.locale, "MMMM yyyy")
                + (root.weekNumbers ? "  ·  " + (Theme.lang === "fr" ? "S" : "W") + root.week(root.now) : "")
            color: root.accent
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: root.px(1)
        }
        Row {
            width: parent.width
            height: parent.height - (weekHead.visible ? weekHead.height + parent.spacing : 0)
            Repeater {
                model: root.layout === "week" ? root.weekDays : []
                delegate: Item {
                    id: day
                    required property var modelData
                    width: parent.width / 7
                    height: parent.height
                    Rectangle {
                        anchors.fill: parent
                        anchors.margins: Math.max(1, Math.round(parent.width * 0.06))
                        radius: Math.min(width / 2, Theme.rounding)
                        color: root.accent
                        visible: day.modelData.today
                    }
                    Column {
                        anchors.centerIn: parent
                        spacing: Math.max(2, Math.round(day.height * 0.06))
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: day.modelData.name
                            color: day.modelData.today ? Theme.bg : root.muted
                            font.family: root.fontFamily
                            font.capitalization: Font.AllUppercase
                            font.letterSpacing: 0.5
                            font.pixelSize: root.px(-3)
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: day.modelData.day
                            color: day.modelData.today ? Theme.bg
                                 : root.weekends && day.modelData.weekend ? Theme.accent2
                                 : root.fg
                            font.family: root.fontFamily
                            font.bold: true
                            font.pixelSize: Math.max(root.px(1), Math.min(root.px(8), Math.round(day.height * 0.34)))
                        }
                    }
                }
            }
        }
    }

    Column {
        visible: root.layout !== "week"
        anchors.fill: parent
        spacing: 6
        Text {
            visible: root.header
            text: root.now.toLocaleDateString(Theme.locale, "MMMM yyyy")
            color: root.accent
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: root.px(3)
        }
        Grid {
            id: grid
            columns: root.columns
            width: parent.width
            readonly property real cellH: (parent.height - (root.header ? root.px(3) + 10 : 0)) / Math.ceil(root.cells.length / root.columns)
            Repeater {
                model: root.cells
                delegate: Item {
                    id: cell
                    required property var modelData
                    width: grid.width / root.columns
                    height: Math.max(root.px(1) + 4, grid.cellH)
                    Rectangle {
                        anchors.centerIn: parent
                        width: Math.min(parent.width, parent.height) * 0.92
                        height: width
                        radius: width / 2
                        color: root.accent
                        visible: !!cell.modelData.today
                    }
                    Text {
                        anchors.centerIn: parent
                        text: cell.modelData.text
                        color: cell.modelData.today ? Theme.bg
                             : cell.modelData.kind === "head" || cell.modelData.kind === "week" ? root.muted
                             : root.weekends && cell.modelData.weekend ? Theme.accent2
                             : root.fg
                        opacity: cell.modelData.kind === "week" ? 0.7 : 1
                        font.family: root.fontFamily
                        font.bold: !!cell.modelData.today
                        font.pixelSize: cell.modelData.kind === "day" ? root.px(1) : root.px(0)
                    }
                }
            }
        }
    }
}
