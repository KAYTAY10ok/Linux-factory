// Linux Factory — month calendar widget.
import QtQuick
import Quickshell

Card {
    id: root
    SystemClock { id: clock; precision: SystemClock.Minutes }
    readonly property date now: clock.date
    readonly property var cells: {
        const y = now.getFullYear(), m = now.getMonth();
        const offset = (new Date(y, m, 1).getDay() + 6) % 7;
        const count = new Date(y, m + 1, 0).getDate();
        const out = [];
        for (let i = 0; i < offset; i++) out.push(0);
        for (let d = 1; d <= count; d++) out.push(d);
        return out;
    }

    Column {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 6
        Text {
            text: Qt.formatDate(root.now, "MMMM yyyy")
            color: Theme.accent
            font.family: Theme.font
            font.bold: true
            font.pixelSize: Theme.fontSize + 3
        }
        Grid {
            id: grid
            columns: 7
            width: parent.width
            Repeater {
                model: Theme.lang === "fr" ? ["L", "M", "M", "J", "V", "S", "D"] : ["M", "T", "W", "T", "F", "S", "S"]
                delegate: Text {
                    required property var modelData
                    width: grid.width / 7
                    horizontalAlignment: Text.AlignHCenter
                    text: modelData
                    color: Theme.muted
                    font.family: Theme.font
                    font.pixelSize: Theme.fontSize
                }
            }
            Repeater {
                model: root.cells
                delegate: Item {
                    required property var modelData
                    width: grid.width / 7
                    height: Theme.fontSize * 2.1
                    readonly property bool today: modelData === root.now.getDate()
                    Rectangle {
                        anchors.centerIn: parent
                        width: parent.height
                        height: parent.height
                        radius: width / 2
                        color: Theme.accent
                        visible: parent.today
                    }
                    Text {
                        anchors.centerIn: parent
                        text: modelData > 0 ? modelData : ""
                        color: parent.today ? Theme.bg : Theme.fg
                        font.family: Theme.font
                        font.pixelSize: Theme.fontSize + 1
                    }
                }
            }
        }
    }
}
