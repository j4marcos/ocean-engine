package io.github.j4marcos.oceanengine;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.net.Uri;
import android.os.Build;
import android.os.IBinder;
import android.util.Log;

/**
 * What the game asks of Android (game/celular.gd): the share sheet, the link that opened it, and staying
 * awake while the world is open to others. Without the last one the system freezes the game as soon as
 * the player goes to the chat app to send the invitation, and nobody could come in.
 */
public class Celular extends Service {
	private static native void contexto(Context c);

	/** The network code asks Android which networks there are, and needs the app for that. */
	public static void prepara(Activity a) {
		System.loadLibrary("ocean_engine");
		contexto(a.getApplicationContext());
	}

	public static void compartilha(Activity a, String texto, String titulo) {
		a.runOnUiThread(() -> {
			Intent i = new Intent(Intent.ACTION_SEND);
			i.setType("text/plain");
			i.putExtra(Intent.EXTRA_TEXT, texto);
			a.startActivity(Intent.createChooser(i, titulo));
		});
	}

	/** The invitation that opened the game or came while it ran; each one is handed over once. */
	public static String convite(Activity a) {
		Intent i = a.getIntent();
		Uri u = i == null ? null : i.getData();
		if (u == null) return "";
		i.setData(null);
		return u.toString();
	}

	public static void segura(Activity a) {
		try {
			a.startForegroundService(new Intent(a, Celular.class));
		} catch (RuntimeException e) {
			// not allowed from the background; the world then only answers while the game is on screen
			Log.w("ocean", "no service: " + e);
		}
	}

	public static void solta(Activity a) {
		a.stopService(new Intent(a, Celular.class));
	}

	@Override
	public int onStartCommand(Intent i, int flags, int id) {
		NotificationManager m = getSystemService(NotificationManager.class);
		m.createNotificationChannel(new NotificationChannel("mundo", "Mundo aberto", NotificationManager.IMPORTANCE_LOW));
		Intent back = getPackageManager().getLaunchIntentForPackage(getPackageName());
		Notification n = new Notification.Builder(this, "mundo")
				.setSmallIcon(android.R.drawable.ic_menu_share)
				.setContentTitle("Seu mundo está aberto")
				.setContentText("Toque para voltar ao jogo")
				.setContentIntent(PendingIntent.getActivity(this, 0, back, PendingIntent.FLAG_IMMUTABLE))
				.setOngoing(true)
				.build();
		if (Build.VERSION.SDK_INT >= 34) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
		else startForeground(1, n);
		return START_NOT_STICKY;
	}

	/** Swiped away from the recent apps: nobody is home any more. */
	@Override
	public void onTaskRemoved(Intent i) {
		stopSelf();
	}

	@Override
	public IBinder onBind(Intent i) {
		return null;
	}
}
