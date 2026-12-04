// Linux Factory — weather widget (wttr.in, refreshed every 15 minutes).
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property string city: Theme.weatherCity
    property string icon: "…"
    property string temp: "--°"
    property string condition: ""
    property string place: city

    function parse(raw) {
        const parts = raw.trim().split("|");
        if (parts.length < 3) return;
        root.icon = parts[0].trim();
        root.temp = parts[1].trim().replace("+", "");
        root.condition = parts[2].trim();
        if (parts.length > 3 && root.city === "") root.place = parts[3].split(",")[0].trim();
    }

    Process {
        id: proc
        command: ["sh", "-c", "curl -fs 'https://wttr.in/" + root.city.replace(/ /g, "+") + "?format=%c|%t|%C|%l&lang=" + Theme.lang + "'"]
        running: true
        stdout: StdioCollector { id: out; onStreamFinished: root.parse(out.text) }
    }
    Timer { interval: 900000; running: true; repeat: true; onTriggered: proc.running = true }

    Row {
        anchors.centerIn: parent
        spacing: Math.round(root.width * 0.06)
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.icon
            font.pixelSize: Math.round(root.height * 0.38)
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Text { text: root.temp; color: Theme.fg; font.family: Theme.font; font.bold: true; font.pixelSize: Math.round(root.height * 0.30) }
            Text { text: root.condition; color: Theme.muted; font.family: Theme.font; font.pixelSize: Math.max(10, Math.round(root.height * 0.10)) }
            Text { text: root.place; visible: text !== ""; color: Theme.accent; font.family: Theme.font; font.pixelSize: Math.max(10, Math.round(root.height * 0.09)) }
        }
    }
}
