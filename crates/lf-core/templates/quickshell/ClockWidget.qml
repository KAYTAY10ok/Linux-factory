// Linux Factory — clock widget.
import QtQuick
import Quickshell

Card {
    id: root
    SystemClock { id: clock; precision: SystemClock.Seconds }

    Column {
        anchors.centerIn: parent
        spacing: 2
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDateTime(clock.date, Theme.clock24h ? "HH:mm" : "hh:mm")
            color: Theme.fg
            font.family: Theme.font
            font.pixelSize: Math.max(14, Math.round(root.height * 0.40))
            font.weight: Font.Bold
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDateTime(clock.date, "dddd d MMMM")
            color: Theme.muted
            font.family: Theme.font
            font.pixelSize: Math.max(10, Math.round(root.height * 0.10))
        }
    }
}
