// Linux Factory — weather widget (wttr.in).
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property string city: Theme.weatherCity
    property string units: "metric"
    property bool details: false
    property bool showPlace: true
    property int refreshMin: 15
    property string icon: "…"
    property string temp: "--°"
    property string condition: ""
    property string humidity: ""
    property string wind: ""
    property string place: city

    function parse(raw) {
        const parts = raw.trim().split("|");
        if (parts.length < 3) return;
        root.icon = parts[0].trim();
        root.temp = parts[1].trim().replace("+", "");
        root.condition = parts[2].trim();
        root.humidity = (parts[3] || "").trim();
        root.wind = (parts[4] || "").trim();
        if (parts.length > 5 && root.city === "") root.place = parts[5].split(",")[0].trim();
    }

    Process {
        id: proc
        command: ["curl", "-fs", "https://wttr.in/" + encodeURIComponent(root.city) + "?format=%c|%t|%C|%h|%w|%l&lang=" + Theme.lang + (root.units === "imperial" ? "&u" : "&m")]
        running: true
        stdout: StdioCollector { id: out; onStreamFinished: root.parse(out.text) }
    }
    Timer { interval: Math.max(5, root.refreshMin) * 60000; running: true; repeat: true; onTriggered: proc.running = true }

    Row {
        anchors.centerIn: parent
        spacing: Math.round(root.innerWidth * 0.06)
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.icon
            font.pixelSize: Math.round(root.innerHeight * 0.5 * root.textScale)
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Text { text: root.temp; color: root.fg; font.family: root.fontFamily; font.bold: true; font.pixelSize: Math.round(root.innerHeight * 0.36 * root.textScale) }
            Text { text: root.condition; color: root.muted; font.family: root.fontFamily; font.pixelSize: root.px(-1) }
            Text {
                visible: root.details && root.humidity !== ""
                text: "💧 " + root.humidity + "   🌬 " + root.wind
                color: root.muted
                font.family: root.fontFamily
                font.pixelSize: root.px(-2)
            }
            Text { text: root.place; visible: root.showPlace && text !== ""; color: root.accent; font.family: root.fontFamily; font.pixelSize: root.px(-2) }
        }
    }
}
