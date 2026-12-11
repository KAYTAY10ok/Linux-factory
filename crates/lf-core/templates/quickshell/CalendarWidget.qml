// Linux Factory — month calendar widget.
import QtQuick
import Quickshell

Card {
    id: root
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

    Column {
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
