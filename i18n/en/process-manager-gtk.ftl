# process-manager-gtk - English

window-title = Process Manager

# Process list columns
col-id = ID
col-pid = PID
col-label = Label
col-program = Program
col-state = State
col-uptime = Uptime
col-restarts = Restarts
col-cpu = CPU
col-memory = Memory

# Actions
action-stop = Stop
action-restart = Restart
action-signal = Signal
action-send-signal = Send signal
action-refresh = Refresh
select-process = Select a process to act on it

# Status
status-connecting = Connecting to the daemon...
status-connected = Connected
status-disconnected = Disconnected - retrying in { $seconds }s
status-error = Error: { $error }
status-stopped = Stopped
status-restarted = Restarted
status-signal-sent = Signal sent
state-waiting = waiting

# Start dialog
action-start = Start...
start-title = Start process
start-search = Filter programs...
start-field-label = Label
start-field-command = Command
start-field-args = Arguments
start-field-env = Environment (KEY=VALUE ...)
start-field-profile = Contract profile
start-run = Start
start-cancel = Cancel
status-started = Started

# Contract sidebar (io.smearor.*1 display + control)
action-contracts = Contracts
group-process = Process
group-environment = Environment Variables
group-actions = Actions
group-profiles = Profiles
row-profiles = Contract Profiles
row-profile = Profile
row-save-profile = Save as profile
action-apply-profile = Apply
action-delete-profile = Delete
group-rotation = Rotation
group-style = Style
group-surface = Surface
row-process = Process
row-path = Path
row-working-dir = Working Directory
row-bus-name = Bus Name
label-external = external
row-orientation = Orientation
row-quarter-turn = Quarter Turn
row-rotation = Rotation Dial
row-fill = Fill
row-fill-strategy = Fill Strategy
row-natural-child-size = Natural Child Size
row-measure-rotated-bounds = Rotated Bounds
row-gesture-rotation = Gesture Rotation
row-animations = Animations
row-animation-speed = Animation Speed (ms)
row-animation-overshoot = Animation Overshoot
row-animation-zoom = Animation Zoom
row-animation-kind = Animation Kind
row-input-region = Input Region
row-color-scheme = Color Scheme
row-theme-name = Theme Name
row-named-colors = Named Colors (name=color,...)
row-background-color = Background Color
row-background-opacity = Background Opacity
row-child-background-color = Child Background Color
row-child-background-opacity = Child Background Opacity
row-click-through = Click Through
row-hidden = Hidden
row-surface-animations = Animations
row-surface-animation-speed = Animation Speed (ms)
row-animation-easing = Animation Easing
group-presentation = Presentation
row-presentation-mode = Mode
row-presentation-layer = Layer
row-exclusive-zone = Exclusive Zone
row-presentation-anchors = Anchors
row-presentation-margins = Margins (px)
row-presentation-keyboard = Keyboard Interactivity
row-presentation-workspaces = All Workspaces
edge-top = Top
edge-bottom = Bottom
edge-left = Left
edge-right = Right
presentation-workspaces-desired = inherent on layer surfaces; toplevels keep it as desired pick
surface-live-region = live input region:
surface-live-region-rects = { $rects ->
    [one] { $rects } rectangle
   *[other] { $rects } rectangles
}
surface-live-region-bounds = bounds ({ $x },{ $y }) { $w }x{ $h }
presentation-live-layer = layer surface, namespace:
presentation-live-toplevel = toplevel surface
choice-off = Off
choice-on = On
color-clear = No color
status-updated = Property set
status-profile-saved = Profile saved
status-profile-applied = Profile applied
status-profile-deleted = Profile deleted
row-themes-installed = Installed themes
named-color-add = Add color
named-color-name = Name
action-add = Add
action-remove = Remove
instance-section = Instance "{ $instance }"
