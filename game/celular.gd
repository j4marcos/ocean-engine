class_name Celular
## Phones: share sheet, invitation links, and a world that stays open while the player is in the chat app.
## Android goes through celular/android/Celular.java, iOS through rust/src/celular.rs.

static var _java: JavaClass
static var _held := false


static func here() -> bool:
	return OS.has_feature("mobile") and not OS.has_feature("web")


static func _app() -> JavaObject:
	return Engine.get_singleton("AndroidRuntime").getActivity()


static func prepare() -> void:
	if OS.get_name() == "Android":
		_java = JavaClassWrapper.wrap("io.github.j4marcos.oceanengine.Celular")
		if _java:
			_java.prepara(_app())


static func share(text: String) -> void:
	print("[celular] compartilhar")
	if _java:
		_java.compartilha(_app(), text, "Enviar o convite")
	elif ClassDB.class_exists("Iphone"):
		ClassDB.class_call_static("Iphone", "share", text)


## The link that opened the game or came while it ran, once. Empty when there is none.
static func link() -> String:
	if _java:
		return str(_java.convite(_app()))
	if ClassDB.class_exists("Iphone"):
		return ClassDB.class_call_static("Iphone", "link")
	return ""


## Keep answering while the game is not on screen?
static func hold(on: bool) -> void:
	if on == _held:
		return
	_held = on
	if _java:
		if on: _java.segura(_app())
		else: _java.solta(_app())


## iOS has no service: it only grants some seconds more, counted from the moment the game leaves.
static func away(gone: bool) -> void:
	if _held and ClassDB.class_exists("Iphone"):
		ClassDB.class_call_static("Iphone", "hold", gone)
