// Linux Factory — image widget.
import QtQuick

Card {
    id: root
    property string source: ""
    Image {
        anchors.fill: parent
        anchors.margins: root.variant === "transparent" ? 0 : 6
        source: root.source === "" ? "" : "file://" + root.source
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
    }
}
