// Linux Factory — a texture (a small tile repeated) over a surface, inside
// its rounded corners: widget cards and the bar.
import QtQuick
import QtQuick.Effects

Item {
    id: root
    property string name: "none"
    property real strength: 0.35
    property color tint: Theme.fg
    property real radius: 0
    // Inverted: the texture covers everything but a rounded hole, `hole*`
    // pixels from each side (the frame around the screen).
    property bool inverted: false
    property real holeLeft: 0
    property real holeTop: 0
    property real holeRight: 0
    property real holeBottom: 0
    // Patterns drawn in white take the tint; grain and paper stay as they are.
    readonly property bool tinted: ["scanlines", "dots", "lines", "grid"].indexOf(name) >= 0
    readonly property bool shown: name !== "" && name !== "none" && strength > 0

    Image {
        id: tile
        anchors.fill: parent
        visible: false
        fillMode: Image.Tile
        smooth: false
        source: root.shown ? Qt.resolvedUrl("textures/" + root.name + ".png") : ""
    }
    MultiEffect {
        anchors.fill: parent
        visible: root.shown
        source: tile
        opacity: root.strength
        colorization: root.tinted ? 1 : 0
        colorizationColor: root.tint
        maskEnabled: true
        maskInverted: root.inverted
        maskSource: mask
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1.0
    }
    Item {
        id: mask
        anchors.fill: parent
        layer.enabled: true
        visible: false
        Rectangle {
            anchors.fill: parent
            anchors.leftMargin: root.inverted ? root.holeLeft : 0
            anchors.topMargin: root.inverted ? root.holeTop : 0
            anchors.rightMargin: root.inverted ? root.holeRight : 0
            anchors.bottomMargin: root.inverted ? root.holeBottom : 0
            radius: root.radius
            color: "black"
        }
    }
}
