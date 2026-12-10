// Linux Factory — an image with rounded corners (or a circle).
import QtQuick
import QtQuick.Effects

Item {
    id: root
    property alias source: img.source
    property int fillMode: Image.PreserveAspectCrop
    property real radius: 0
    property bool circle: false
    readonly property alias status: img.status

    Image {
        id: img
        anchors.fill: parent
        visible: false
        fillMode: root.fillMode
        asynchronous: true
        sourceSize.width: Math.max(1, root.width * 2)
    }
    MultiEffect {
        anchors.fill: img
        source: img
        maskEnabled: true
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
            readonly property real side: Math.min(parent.width, parent.height)
            width: root.circle ? side : parent.width
            height: root.circle ? side : parent.height
            anchors.centerIn: parent
            radius: root.circle ? side / 2 : root.radius
            color: "black"
        }
    }
}
