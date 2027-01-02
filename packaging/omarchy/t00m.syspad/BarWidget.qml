import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui

// Due records of the syspad notes. The list opens on a click, a row opens its note.
BarWidget {
  id: root
  moduleName: "t00m.syspad"
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  property int due: 0
  property int overdue: 0
  property int boxes: 0
  property var records: []
  property bool failed: false
  property bool popupOpen: false
  readonly property int shownRecords: 12
  function close() { popupOpen = false }

  function read(text) {
    try {
      const work = JSON.parse(text)
      // A title is cut here, so a strange note can't stretch the card.
      const rows = work.records.slice(0, shownRecords).map(r => ({
        file: String(r.file), title: String(r.title).slice(0, 80), work: String(r.work), due: r.due ? String(r.due) : ""
      }))
      overdue = work.overdue
      due = work.overdue + work.today
      boxes = work.open_boxes
      records = rows
      failed = false
    } catch (e) {
      failed = true
    }
  }

  function start(args) {
    Quickshell.execDetached(["syspad"].concat(args))
    close()
  }

  Commons.Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  Process {
    id: reader
    command: ["syspad", "--tasks", "--json"]
    stdout: StdioCollector { onStreamFinished: root.read(text) }
  }

  Timer {
    interval: 300000
    running: true
    repeat: true
    triggeredOnStart: true
    onTriggered: reader.running = true
  }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: root.due > 0 ? "󰠮 " + Commons.I18n.formatNumber(root.due) : "󰠮"
    active: root.overdue > 0
    tooltipText: root.failed ? strings.t("failed") : strings.tn("due", root.due).arg(Commons.I18n.formatNumber(root.due))
    onPressed: function(mouseButton) {
      if (mouseButton === Qt.RightButton) {
        root.start(["--new"])
        return
      }
      reader.running = true
      root.popupOpen = !root.popupOpen
    }
  }

  PopupCard {
    id: popup
    anchorItem: root
    bar: root.bar
    owner: root
    open: root.popupOpen
    contentWidth: popup.fittedContentWidth(Style.space(380))
    contentHeight: popup.fittedContentHeight(column.implicitHeight)

    Column {
      id: column
      width: parent.width
      spacing: Style.space(6)

      Text {
        textFormat: Text.PlainText
        text: root.failed ? strings.t("failed") : strings.tn("due", root.due).arg(Commons.I18n.formatNumber(root.due))
        color: Commons.Color.popups.text
        font.family: Style.font.family
        font.pixelSize: Style.font.subtitle
        font.bold: true
      }

      Repeater {
        model: root.records
        delegate: Item {
          id: row
          required property var modelData
          width: column.width
          height: line.implicitHeight + Style.space(6)

          Rectangle {
            anchors.fill: parent
            radius: Style.space(4)
            color: Commons.Color.popups.text
            opacity: area.containsMouse ? 0.12 : 0
          }
          Text {
            id: line
            anchors.left: parent.left
            anchors.right: date.left
            anchors.margins: Style.space(4)
            anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            elide: Text.ElideRight
            text: row.modelData.title
            color: Commons.Color.popups.text
            font.family: Style.font.family
            font.pixelSize: Style.font.body
          }
          Text {
            id: date
            anchors.right: parent.right
            anchors.rightMargin: Style.space(4)
            anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: row.modelData.due || row.modelData.work
            color: Commons.Color.popups.text
            opacity: 0.7
            font.family: Style.font.family
            font.pixelSize: Style.font.body
          }
          MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.start(["--open", row.modelData.file])
          }
        }
      }

      Text {
        textFormat: Text.PlainText
        text: strings.tn("boxes", root.boxes).arg(Commons.I18n.formatNumber(root.boxes))
        color: Commons.Color.popups.text
        opacity: 0.7
        font.family: Style.font.family
        font.pixelSize: Style.font.body
      }
    }
  }
}
