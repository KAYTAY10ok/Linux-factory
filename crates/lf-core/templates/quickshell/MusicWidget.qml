// Linux Factory — music widget (any MPRIS player: Spotify, Firefox, mpv…).
import QtQuick
import Quickshell
import Quickshell.Services.Mpris

Card {
    id: root
    property string layout: "row"
    property string player: ""
    property bool showArt: true
    property string artShape: "square"
    property bool controls: true
    property bool progress: true

    // The preferred player, else one that plays, else the first.
    readonly property var current: {
        const all = Mpris.players.values;
        const want = player.toLowerCase();
        if (want !== "") {
            const p = all.find(p => (p.identity + " " + p.desktopEntry + " " + p.dbusName).toLowerCase().includes(want));
            if (p) return p;
        }
        return all.find(p => p.isPlaying) || (all.length > 0 ? all[0] : null);
    }
    readonly property bool card: layout === "card"
    // MPRIS does not push the position: ask for it while playing.
    Timer {
        interval: 1000
        repeat: true
        running: root.progress && root.current !== null && root.current.isPlaying
        onTriggered: root.current.positionChanged()
    }

    Item {
        id: cover
        visible: root.showArt
        readonly property real side: root.card ? Math.min(root.innerWidth, root.innerHeight * 0.55) : root.innerHeight
        readonly property bool vinyl: root.artShape === "vinyl"
        width: side
        height: side
        x: root.card ? (root.innerWidth - side) / 2 : 0
        // Vinyl: a dark record with grooves, the cover as its label.
        Rectangle {
            visible: cover.vinyl
            anchors.fill: parent
            radius: width / 2
            color: "#141418"
            border.width: Math.max(1, Math.round(width * 0.012))
            border.color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.2)
            Repeater {
                model: 3
                delegate: Rectangle {
                    required property int index
                    anchors.centerIn: parent
                    width: parent.width * (0.9 - index * 0.07)
                    height: width
                    radius: width / 2
                    color: "transparent"
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.07)
                }
            }
        }
        RoundedImage {
            id: art
            anchors.centerIn: parent
            width: cover.vinyl ? parent.width * 0.62 : parent.width
            height: width
            circle: root.artShape !== "square"
            radius: Math.max(4, root.cardRadius / 2)
            source: root.current ? root.current.trackArtUrl : ""
        }
        Rectangle {
            anchors.fill: art
            visible: art.status !== Image.Ready
            radius: art.circle ? width / 2 : art.radius
            color: Qt.rgba(root.accent.r, root.accent.g, root.accent.b, cover.vinyl ? 0.55 : 0.18)
            Text { anchors.centerIn: parent; text: "♪"; color: cover.vinyl ? root.fg : root.accent; font.pixelSize: Math.round(parent.height * 0.45) }
        }
        Rectangle {
            visible: cover.vinyl
            anchors.centerIn: parent
            width: Math.max(4, parent.width * 0.07)
            height: width
            radius: width / 2
            color: Theme.bg
        }
        // The record spins while it plays.
        NumberAnimation on rotation {
            from: 0
            to: 360
            duration: 9000
            loops: Animation.Infinite
            running: cover.vinyl
            paused: running && !(root.current && root.current.isPlaying)
        }
    }

    Column {
        id: info
        x: root.card || !root.showArt ? 0 : cover.width + 12
        y: root.card && root.showArt ? cover.height + 8 : (root.innerHeight - height) / 2
        width: root.innerWidth - x
        spacing: 4
        Text {
            width: parent.width
            horizontalAlignment: root.card ? Text.AlignHCenter : Text.AlignLeft
            elide: Text.ElideRight
            text: root.current ? root.current.trackTitle : (Theme.lang === "fr" ? "Rien en lecture" : "Nothing playing")
            color: root.fg
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: root.px(3)
        }
        Text {
            width: parent.width
            horizontalAlignment: root.card ? Text.AlignHCenter : Text.AlignLeft
            elide: Text.ElideRight
            visible: text !== ""
            text: root.current ? root.current.trackArtist : ""
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: root.px(1)
        }
        Rectangle {
            visible: root.progress && root.current !== null && root.current.lengthSupported && root.current.length > 0
            width: parent.width
            height: 4
            radius: 2
            color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.14)
            Rectangle {
                width: root.current && root.current.length > 0 ? parent.width * Math.min(1, root.current.position / root.current.length) : 0
                height: parent.height
                radius: 2
                color: root.accent
                Behavior on width { NumberAnimation { duration: 900 } }
            }
        }
        Row {
            visible: root.controls
            anchors.horizontalCenter: root.card ? parent.horizontalCenter : undefined
            spacing: 18
            Repeater {
                model: [
                    { glyph: "\uf048", action: "previous" },
                    { glyph: root.current && root.current.isPlaying ? "\uf04c" : "\uf04b", action: "toggle" },
                    { glyph: "\uf051", action: "next" }
                ]
                delegate: Text {
                    id: button
                    required property var modelData
                    text: modelData.glyph
                    color: mouse.containsMouse ? root.accent : root.fg
                    // Nerd Font glyphs.
                    font.family: Theme.monoFont
                    font.pixelSize: root.px(4)
                    MouseArea {
                        id: mouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            const p = root.current;
                            if (!p) return;
                            if (button.modelData.action === "previous") p.previous();
                            else if (button.modelData.action === "next") p.next();
                            else p.togglePlaying();
                        }
                    }
                }
            }
        }
    }
}
