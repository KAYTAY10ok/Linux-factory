// Linux Factory — audio visualizer widget (cava raw output).
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property var values: []

    Process {
        command: ["cava", "-p", Quickshell.env("HOME") + "/.config/cava/lf-raw.conf"]
        running: true
        stdout: SplitParser {
            onRead: data => root.values = data.split(";").filter(s => s.length > 0).map(Number)
        }
    }

    Row {
        id: bars
        anchors.fill: parent
        anchors.margins: 12
        spacing: 3
        Repeater {
            model: root.values.length
            delegate: Rectangle {
                required property int index
                width: (bars.width - (root.values.length - 1) * bars.spacing) / Math.max(1, root.values.length)
                height: Math.max(3, bars.height * (root.values[index] || 0) / 100)
                anchors.bottom: parent.bottom
                radius: Math.min(3, width / 2)
                gradient: Gradient {
                    GradientStop { position: 0; color: Theme.accent }
                    GradientStop { position: 1; color: Theme.accent2 }
                }
            }
        }
    }
}
