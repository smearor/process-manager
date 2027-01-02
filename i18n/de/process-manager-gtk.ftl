# process-manager-gtk - Deutsch

window-title = Process Manager

# Prozessliste-Spalten
col-id = ID
col-pid = PID
col-label = Label
col-program = Programm
col-state = Zustand
col-uptime = Laufzeit
col-restarts = Restarts
col-cpu = CPU
col-memory = Speicher

# Aktionen
action-stop = Stoppen
action-restart = Neustarten
action-signal = Signal
action-send-signal = Signal senden
action-refresh = Aktualisieren
select-process = Prozess auswählen, um zu agieren

# Status
status-connecting = Verbinde mit dem Daemon...
status-connected = Verbunden
status-disconnected = Getrennt - neuer Versuch in { $seconds }s
status-error = Fehler: { $error }
status-stopped = Gestoppt
status-restarted = Neugestartet
status-signal-sent = Signal gesendet
state-waiting = wartet

# Start-Dialog
action-start = Starten...
start-title = Prozess starten
start-search = Programme filtern...
start-field-label = Label
start-field-command = Befehl
start-field-args = Argumente
start-field-env = Umgebung (SCHLUESSEL=WERT ...)
start-field-profile = Contract-Profil
start-run = Starten
start-cancel = Abbrechen
status-started = Gestartet

# Contract-Sidebar (io.smearor.*1 Anzeige + Steuerung)
action-contracts = Contracts
group-process = Prozess
group-environment = Umgebungsvariablen
group-actions = Aktionen
group-profiles = Profile
row-profiles = Contract-Profile
row-profile = Profil
row-save-profile = Als Profil speichern
action-apply-profile = Anwenden
action-delete-profile = Loeschen
group-rotation = Rotation
group-style = Stil
group-surface = Oberflaeche
row-process = Prozess
row-path = Pfad
row-working-dir = Arbeitsverzeichnis
row-bus-name = Bus-Name
label-external = extern
row-orientation = Ausrichtung
row-quarter-turn = Vierteldrehung
row-rotation = Drehregler
row-fill = Fuellen
row-fill-strategy = Fuellstrategie
row-natural-child-size = Natuerliche Groesse
row-measure-rotated-bounds = Rotierte Grenzen
row-gesture-rotation = Gesten-Rotation
row-animations = Animationen
row-animation-speed = Animationsdauer (ms)
row-animation-overshoot = Animations-Ueberschwingen
row-animation-zoom = Animations-Zoom
row-animation-kind = Animationsart
row-input-region = Eingabebereich
row-color-scheme = Farbschema
row-theme-name = Theme-Name
row-named-colors = Benannte Farben (name=farbe,...)
row-background-color = Hintergrundfarbe
row-background-opacity = Hintergrund-Deckkraft
row-child-background-color = Kind-Hintergrundfarbe
row-child-background-opacity = Kind-Hintergrund-Deckkraft
row-click-through = Klickdurchlass
row-hidden = Versteckt
row-surface-animations = Animationen
row-surface-animation-speed = Animationsdauer (ms)
row-animation-easing = Animations-Easing
group-presentation = Darstellung
row-presentation-mode = Modus
row-presentation-layer = Ebene
row-exclusive-zone = Exklusivbereich
row-presentation-anchors = Anker
row-presentation-margins = Ränder (px)
row-presentation-keyboard = Tastaturinteraktion
row-presentation-workspaces = Alle Arbeitsflächen
edge-top = Oben
edge-bottom = Unten
edge-left = Links
edge-right = Rechts
presentation-workspaces-desired = auf Layer-Surfaces implizit; Toplevels behalten es als Wunschwert
surface-live-region = Live-Input-Region:
surface-live-region-rects = { $rects ->
    [one] { $rects } Rechteck
   *[other] { $rects } Rechtecke
}
surface-live-region-bounds = Gesamtbereich ({ $x },{ $y }) { $w }x{ $h }
presentation-live-layer = Layer-Surface, Namespace:
presentation-live-toplevel = Toplevel-Surface
choice-off = Aus
choice-on = Ein
color-clear = Keine Farbe
status-updated = Eigenschaft gesetzt
status-profile-saved = Profil gespeichert
status-profile-applied = Profil angewendet
status-profile-deleted = Profil geloescht
row-themes-installed = Installierte Themes
named-color-add = Farbe hinzufuegen
named-color-name = Name
action-add = Hinzufuegen
action-remove = Entfernen
instance-section = Instanz "{ $instance }"
