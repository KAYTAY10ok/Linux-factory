// Linux Factory — image widget.
import QtQuick

Card {
    id: root
    property string source: ""
    property string fit: "cover"
    property bool circle: false
    RoundedImage {
        anchors.fill: parent
        source: root.source === "" ? "" : "file://" + root.source
        fillMode: root.fit === "contain" ? Image.PreserveAspectFit : root.fit === "stretch" ? Image.Stretch : Image.PreserveAspectCrop
        radius: Math.max(0, root.cardRadius - root.padding / 2)
        circle: root.circle
    }
}
