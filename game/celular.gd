class_name Celular
## Phones: share sheet, invitation links, and a world that stays open while the player is in the chat app.
## The Java side is celular/android/Celular.java.

static var _java: JavaClass
static var _held := false


static func here() -> bool:
	return OS.get_name() == "Android"


static func _app() -> JavaObject:
	return Engine.get_singleton("AndroidRuntime").getActivity()


static func prepare() -> void:
	if OS.get_name() == "Android":
		_java = JavaClassWrapper.wrap("io.github.j4marcos.oceanengine.Celular")
		if _java:
			_java.prepara(_app())


static func share(text: String, title := "Enviar o convite") -> void:
	print("[celular] compartilhar")
	if _java:
		_java.compartilha(_app(), text, title)


## The link that opened the game or came while it ran, once. Empty when there is none.
static func link() -> String:
	if _java:
		return str(_java.convite(_app()))
	return ""


## Keep answering while the game is not on screen?
static func hold(on: bool) -> void:
	if on == _held:
		return
	_held = on
	if _java:
		if on: _java.segura(_app())
		else: _java.solta(_app())
