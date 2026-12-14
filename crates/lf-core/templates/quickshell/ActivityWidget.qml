// Linux Factory — activity widget: contributions a day, as a grid of weeks,
// from the git repositories on this PC or a public GitHub profile.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property string source: "git"
    property string user: ""
    property string folder: "~"
    property string author: ""
    property int weeks: 18
    property string shape: "square"
    property string title: ""
    property bool summary: true
    property bool legend: false
    property int refreshMin: 30
    // Contributions ("yyyy-MM-dd" → count) and, from GitHub, levels (0-4).
    property var counts: ({})
    property var levels: ({})
    property bool loaded: false
    readonly property bool fr: Theme.lang === "fr"
    readonly property int columns: Math.max(4, Math.min(53, weeks))
    readonly property bool missing: source === "github" && user === ""
    readonly property string script: decodeURIComponent(Qt.resolvedUrl("activity.sh").toString().replace(/^file:\/\//, ""))

    SystemClock { id: clock; precision: SystemClock.Hours }

    function key(d) { return Qt.formatDate(d, "yyyy-MM-dd"); }
    function parse(text) {
        if (text.trim() === "" && root.loaded) return;
        const c = {}, l = {};
        for (const line of text.split("\n")) {
            const p = line.trim().split(/\s+/);
            if (p.length < 3) continue;
            const lv = parseInt(p[0]), n = parseInt(p[1]);
            if (n >= 0) c[p[2]] = (c[p[2]] || 0) + n;
            if (lv >= 0) l[p[2]] = lv;
        }
        root.counts = c;
        root.levels = l;
        root.loaded = true;
    }
    // The days shown, week by week from the oldest: { level, future }, then
    // the total. Weeks start on Monday in French, on Sunday in English.
    readonly property var days: {
        const now = clock.date;
        const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
        const d = new Date(today.getTime());
        d.setDate(d.getDate() - (fr ? (d.getDay() + 6) % 7 : d.getDay()) - (columns - 1) * 7);
        const keys = [];
        for (let i = 0; i < columns * 7; i++) {
            keys.push(d > today ? "" : key(d));
            d.setDate(d.getDate() + 1);
        }
        let max = 0, total = 0, known = false;
        for (const k of keys) {
            if (k !== "" && counts[k] !== undefined) {
                max = Math.max(max, counts[k]);
                total += counts[k];
                known = true;
            }
        }
        const cells = keys.map(k => {
            if (k === "") return { level: 0, future: true };
            if (levels[k] !== undefined) return { level: levels[k], future: false };
            const n = counts[k] || 0;
            return { level: n > 0 ? Math.max(1, Math.min(4, Math.ceil(4 * n / max))) : 0, future: false };
        });
        return { cells: cells, total: known ? total : -1 };
    }
    function shade(level) {
        if (level <= 0) return Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.09);
        return Qt.rgba(root.accent.r, root.accent.g, root.accent.b, [0.3, 0.5, 0.75, 1][Math.min(4, level) - 1]);
    }

    Process {
        id: proc
        command: ["sh", root.script, root.source, root.source === "github" ? root.user : root.folder, root.author, String(root.columns * 7)]
        running: !root.missing
        stdout: StdioCollector { id: out; onStreamFinished: root.parse(out.text) }
    }
    Timer {
        interval: Math.max(5, root.refreshMin) * 60000
        running: !root.missing
        repeat: true
        onTriggered: proc.running = true
    }

    Item {
        id: head
        width: parent.width
        height: visible ? root.px(1) + 6 : 0
        visible: root.title !== "" || root.summary
        Text {
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - total.implicitWidth - 8
            text: root.title
            elide: Text.ElideRight
            color: root.fg
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: root.px(1)
        }
        Text {
            id: total
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            visible: root.summary
            text: root.missing ? (root.fr ? "Compte GitHub ?" : "GitHub account?")
                : root.days.total < 0 ? ""
                : root.fr ? root.days.total + " contribution" + (root.days.total > 1 ? "s" : "")
                : root.days.total + " contribution" + (root.days.total === 1 ? "" : "s")
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: root.px(-1)
        }
    }

    // One unit is a cell and the gap after it.
    readonly property real room: innerHeight - head.height - (legend ? root.px(-2) + 8 : 0)
    readonly property real unit: Math.max(3, Math.min(innerWidth / (columns - 0.2), room / 6.8))
    readonly property int gap: Math.max(1, Math.round(unit * 0.2))
    readonly property int cell: Math.max(2, Math.floor(unit - gap))

    Grid {
        id: grid
        anchors.horizontalCenter: parent.horizontalCenter
        y: head.height + Math.max(0, (root.room - height) / 2)
        rows: 7
        flow: Grid.TopToBottom
        spacing: root.gap
        Repeater {
            model: root.days.cells
            delegate: Rectangle {
                required property var modelData
                width: root.cell
                height: root.cell
                radius: root.shape === "round" ? root.cell / 2 : Math.min(3, root.cell / 4)
                color: root.shade(modelData.level)
                opacity: modelData.future ? 0 : 1
            }
        }
    }

    Row {
        visible: root.legend
        anchors.right: grid.right
        anchors.bottom: parent.bottom
        spacing: Math.max(2, root.gap)
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.fr ? "Moins" : "Less"
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: root.px(-2)
        }
        Repeater {
            model: 5
            delegate: Rectangle {
                required property int index
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(root.cell, root.px(-2))
                height: width
                radius: root.shape === "round" ? width / 2 : Math.min(3, width / 4)
                color: root.shade(index)
            }
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.fr ? "Plus" : "More"
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: root.px(-2)
        }
    }
}
