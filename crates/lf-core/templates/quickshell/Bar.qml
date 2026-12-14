// Linux Factory — Quickshell bar, on any edge of the screen.
// Styles: pills, solid, floating, minimal, islands (one floating pill per
// group of modules) and frame (the bar continues as a thin border around the
// whole screen, its inner corners rounded like the windows).
import QtQuick
import QtQuick.Shapes
import Quickshell
import Quickshell.Wayland

Scope {
    id: root
    property var modelScreen
    property string position: "top"
    property string barStyle: "solid"
    property int barHeight: 28
    property int barMargin: 0
    property int frameWidth: 10
    property string texture: "none"
    property real textureStrength: 0.3
    property var leftModules: []
    property var centerModules: []
    property var rightModules: []

    readonly property bool vertical: position === "left" || position === "right"
    readonly property bool framed: barStyle === "frame"
    readonly property bool detached: barStyle === "floating" || barStyle === "islands"
    readonly property color frameColor: Qt.rgba(Theme.bg.r, Theme.bg.g, Theme.bg.b, Theme.barOpacity)
    readonly property int frameRadius: Theme.rounding + Math.round(Theme.gapsOut / 2)

    PanelWindow {
        id: bar
        screen: root.modelScreen
        color: "transparent"
        WlrLayershell.namespace: "lf-bar"
        anchors {
            top: root.position !== "bottom"
            bottom: root.position !== "top"
            left: root.position !== "right"
            right: root.position !== "left"
        }
        margins {
            top: root.position === "top" ? (root.detached ? root.barMargin : 0) : (root.vertical && root.detached ? Theme.gapsOut : 0)
            bottom: root.position === "bottom" ? (root.detached ? root.barMargin : 0) : (root.vertical && root.detached ? Theme.gapsOut : 0)
            left: root.position === "left" ? (root.detached ? root.barMargin : 0) : (!root.vertical && root.detached ? Theme.gapsOut : 0)
            right: root.position === "right" ? (root.detached ? root.barMargin : 0) : (!root.vertical && root.detached ? Theme.gapsOut : 0)
        }
        implicitHeight: root.vertical ? 0 : root.barHeight
        implicitWidth: root.vertical ? root.barHeight : 0

        Rectangle {
            anchors.fill: parent
            visible: root.barStyle === "solid" || root.barStyle === "floating" || root.framed
            radius: root.barStyle === "floating" ? Theme.rounding : 0
            color: root.framed ? root.frameColor : Qt.rgba(Theme.bg.r, Theme.bg.g, Theme.bg.b, Theme.barOpacity * 0.8)
            border.width: root.barStyle === "floating" ? 1 : 0
            border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.12)
        }
        Texture {
            anchors.fill: parent
            name: root.barStyle === "solid" || root.barStyle === "floating" || root.framed ? root.texture : "none"
            strength: root.textureStrength
            radius: root.barStyle === "floating" ? Theme.rounding : 0
        }

        Group {
            mods: root.leftModules
            anchors.left: root.vertical ? undefined : parent.left
            anchors.top: root.vertical ? parent.top : undefined
            anchors.leftMargin: root.barStyle === "islands" ? 0 : 10
            anchors.topMargin: root.barStyle === "islands" ? 0 : 10
            anchors.verticalCenter: root.vertical ? undefined : parent.verticalCenter
            anchors.horizontalCenter: root.vertical ? parent.horizontalCenter : undefined
        }
        Group {
            mods: root.centerModules
            anchors.centerIn: parent
        }
        Group {
            mods: root.rightModules
            anchors.right: root.vertical ? undefined : parent.right
            anchors.bottom: root.vertical ? parent.bottom : undefined
            anchors.rightMargin: root.barStyle === "islands" ? 0 : 10
            anchors.bottomMargin: root.barStyle === "islands" ? 0 : 10
            anchors.verticalCenter: root.vertical ? undefined : parent.verticalCenter
            anchors.horizontalCenter: root.vertical ? parent.horizontalCenter : undefined
        }
    }

    // One group of modules: a row (or a column), its own pill in the islands style.
    component Group: Item {
        id: group
        property var mods: []
        readonly property bool island: root.barStyle === "islands"
        readonly property int pad: island ? 10 : 0
        visible: mods.length > 0
        implicitWidth: root.vertical ? (island ? root.barHeight : grid.implicitWidth) : grid.implicitWidth + 2 * pad
        implicitHeight: root.vertical ? grid.implicitHeight + 2 * pad : (island ? root.barHeight : grid.implicitHeight)
        width: implicitWidth
        height: implicitHeight

        Rectangle {
            anchors.fill: parent
            visible: group.island
            radius: Math.min(Theme.rounding, root.barHeight / 2)
            color: Qt.rgba(Theme.bg.r, Theme.bg.g, Theme.bg.b, Theme.barOpacity)
            border.width: 1
            border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.1)
        }
        Texture {
            anchors.fill: parent
            name: group.island ? root.texture : "none"
            strength: root.textureStrength
            radius: Math.min(Theme.rounding, root.barHeight / 2)
        }
        Grid {
            id: grid
            anchors.centerIn: parent
            columns: root.vertical ? 1 : Math.max(1, group.mods.length)
            rows: root.vertical ? Math.max(1, group.mods.length) : 1
            spacing: root.vertical ? 8 : 6
            horizontalItemAlignment: Grid.AlignHCenter
            verticalItemAlignment: Grid.AlignVCenter
            Repeater {
                model: group.mods
                delegate: BarModule {
                    required property var modelData
                    name: modelData
                    pill: root.barStyle === "pills"
                    barHeight: root.barHeight
                    vertical: root.vertical
                }
            }
        }
    }

    // Frame style: the border around the screen, drawn over the windows'
    // edges so their corners meet a rounded inner edge. It lets clicks through.
    PanelWindow {
        id: frame
        visible: root.framed
        screen: root.modelScreen
        color: "transparent"
        WlrLayershell.namespace: "lf-frame"
        WlrLayershell.layer: WlrLayer.Top
        exclusionMode: ExclusionMode.Ignore
        mask: Region {}
        anchors { top: true; bottom: true; left: true; right: true }
        margins {
            top: root.position === "top" ? root.barHeight : 0
            bottom: root.position === "bottom" ? root.barHeight : 0
            left: root.position === "left" ? root.barHeight : 0
            right: root.position === "right" ? root.barHeight : 0
        }
        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer
            ShapePath {
                fillColor: root.frameColor
                strokeColor: "transparent"
                strokeWidth: 0
                fillRule: ShapePath.OddEvenFill
                PathRectangle { x: 0; y: 0; width: frame.width; height: frame.height }
                PathRectangle {
                    x: root.position === "left" ? 0 : root.frameWidth
                    y: root.position === "top" ? 0 : root.frameWidth
                    width: frame.width - x - (root.position === "right" ? 0 : root.frameWidth)
                    height: frame.height - y - (root.position === "bottom" ? 0 : root.frameWidth)
                    radius: root.frameRadius
                }
            }
        }
        Texture {
            anchors.fill: parent
            name: root.texture
            strength: root.textureStrength
            radius: root.frameRadius
            inverted: true
            holeLeft: root.position === "left" ? 0 : root.frameWidth
            holeTop: root.position === "top" ? 0 : root.frameWidth
            holeRight: root.position === "right" ? 0 : root.frameWidth
            holeBottom: root.position === "bottom" ? 0 : root.frameWidth
        }
    }

    // The frame's other edges keep windows off it.
    component Edge: PanelWindow {
        property string edge
        visible: root.framed && root.position !== edge
        screen: root.modelScreen
        color: "transparent"
        WlrLayershell.namespace: "lf-frame-edge"
        mask: Region {}
        exclusiveZone: root.frameWidth
        anchors {
            top: edge !== "bottom"
            bottom: edge !== "top"
            left: edge !== "right"
            right: edge !== "left"
        }
        implicitHeight: edge === "top" || edge === "bottom" ? root.frameWidth : 0
        implicitWidth: edge === "left" || edge === "right" ? root.frameWidth : 0
    }
    Edge { edge: "top" }
    Edge { edge: "bottom" }
    Edge { edge: "left" }
    Edge { edge: "right" }
}
