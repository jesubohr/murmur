import React, { useEffect, useState } from 'react';
import {
  ActivityIndicator,
  Alert,
  AppState,
  BackHandler,
  Modal,
  NativeModules,
  PermissionsAndroid,
  Pressable,
  ScrollView,
  StatusBar,
  StyleSheet,
  Switch,
  Text,
  TextInput,
  useColorScheme,
  View,
} from 'react-native';
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context';

type Status = {
  connected: boolean;
  microphone: boolean;
  notifications: boolean;
  floating: boolean;
  notification: boolean;
  completed: boolean;
  saveHistory: boolean;
  models: string[];
  model: string;
  language: string;
  appLanguage: string;
  systemLanguage: string;
  history: string;
};
type Entry = { time: number; text: string };
type Picker = 'model' | 'language' | 'appLanguage';
type Page = 'home' | 'history' | 'setup';
const native: {
  status(): Promise<Status>;
  action(name: string): void;
  practiceFocused(focused: boolean): void;
  setOption(key: string, value: string): void;
} = NativeModules.Murmur;

const names: Record<string, string> = {
  en: 'English',
  es: 'Español',
  it: 'Italiano',
  pt: 'Português',
  fr: 'Français',
  de: 'Deutsch',
  ru: 'Русский',
  uk: 'Українська',
};
const dark = {
  bg: '#15161b',
  panel: '#202127',
  line: '#34353e',
  fg: '#f5f5fb',
  muted: '#acb4ca',
  accent: '#ae9aff',
  ink: '#1b1334',
  soft: '#302b46',
  green: '#61d79a',
  danger: '#ffaba3',
};
const light = {
  bg: '#f6f6fa',
  panel: '#ffffff',
  line: '#dedee8',
  fg: '#1b1c24',
  muted: '#596178',
  accent: '#6144cd',
  ink: '#ffffff',
  soft: '#ece7ff',
  green: '#19764d',
  danger: '#af2922',
};

export default function App() {
  return (
    <SafeAreaProvider>
      <Murmur />
    </SafeAreaProvider>
  );
}

function Murmur() {
  const night = useColorScheme() === 'dark';
  const c = night ? dark : light;
  const s = night ? darkStyles : lightStyles;
  const [state, setState] = useState<Status>();
  const [failed, setFailed] = useState(false);
  const [page, setPage] = useState<Page>('home');
  const [step, setStep] = useState(0);
  const [picker, setPicker] = useState<Picker>();
  const [practice, setPractice] = useState('');
  const refresh = () =>
    native
      .status()
      .then((next) => {
        setState(next);
        setFailed(false);
      })
      .catch(() => setFailed(true));
  useEffect(() => {
    refresh();
    const listener = AppState.addEventListener('change', (v) => {
      if (v === 'active') refresh();
    });
    return () => listener.remove();
  }, []);
  const setup = page === 'setup' || !state?.completed;
  useEffect(() => {
    if (setup && step === 4) return () => native.practiceFocused(false);
  }, [setup, step]);
  const back = () => {
    if (setup && step > 0) setStep(step - 1);
    else if (page !== 'home') setPage('home');
    else return false;
    return true;
  };
  useEffect(() => {
    const listener = BackHandler.addEventListener('hardwareBackPress', back);
    return () => listener.remove();
  });
  const es =
    (state?.appLanguage === 'system'
      ? state.systemLanguage
      : state?.appLanguage) === 'es';
  const t = (en: string, spanish: string) => (es ? spanish : en);
  const button = (
    label: string,
    onPress: () => void,
    primary = false,
    disabled = false
  ) => (
    <Pressable
      accessibilityRole="button"
      disabled={disabled}
      onPress={onPress}
      style={({ pressed }) => [
        s.button,
        primary && s.primary,
        { opacity: disabled ? 0.42 : pressed ? 0.65 : 1 },
      ]}
    >
      <Text
        style={[s.bold, { color: primary ? c.ink : c.fg, textAlign: 'center' }]}
      >
        {label}
      </Text>
    </Pressable>
  );
  if (!state || failed)
    return (
      <SafeAreaView style={[s.root, s.center]}>
        {failed ? (
          button(
            t(
              'Could not load settings. Try again',
              'Error al cargar. Reintentar'
            ),
            refresh
          )
        ) : (
          <ActivityIndicator color={c.accent} />
        )}
      </SafeAreaView>
    );
  const save = (key: string, value: boolean | string) => {
    native.setOption(key, String(value));
    refresh();
  };
  const ready =
    state.connected &&
    state.microphone &&
    (state.floating || (state.notification && state.notifications));
  const history: Entry[] = JSON.parse(state.history).reverse();
  const titles = {
    model: t('Speech model', 'Modelo de voz'),
    language: t('Speech language', 'Idioma de dictado'),
    appLanguage: t('App language', 'Idioma de la app'),
  };
  const options = {
    model: state.models,
    language: ['auto', ...state.model.split('-')],
    appLanguage: ['system', 'en', 'es'],
  };
  const label = (value: string) => {
    if (value === 'auto') return t('Auto-detect', 'Detectar automáticamente');
    if (value === 'system') return t('System default', 'Idioma del sistema');
    return (
      names[value] ?? 'TinyASR · ' + value.toUpperCase().replaceAll('-', ' / ')
    );
  };
  const row = (title: string, detail: string, onPress: () => void) => (
    <Pressable
      accessibilityRole="button"
      onPress={onPress}
      style={({ pressed }) => [s.row, pressed && s.pressed]}
    >
      <View style={s.expand}>
        <Text style={s.bold}>{title}</Text>
        {!!detail && <Text style={s.body}>{detail}</Text>}
      </View>
      <Text style={s.arrow}>›</Text>
    </Pressable>
  );
  const select = (key: Picker) =>
    row(titles[key], label(state[key]), () => setPicker(key));
  const toggle = (
    title: string,
    key: 'floating' | 'notification' | 'saveHistory',
    detail = ''
  ) => (
    <View style={s.row}>
      <View style={s.expand}>
        <Text style={s.bold}>{title}</Text>
        {!!detail && <Text style={s.body}>{detail}</Text>}
      </View>
      <Switch
        accessibilityLabel={title}
        value={state[key]}
        onValueChange={(value) => {
          save(key, value);
          if (key === 'notification' && value && !state.notifications)
            ask('notifications');
        }}
        trackColor={{ true: c.accent }}
        thumbColor={state[key] ? '#ffffff' : undefined}
      />
    </View>
  );
  async function ask(permission: 'microphone' | 'notifications') {
    const result = await PermissionsAndroid.request(
      permission === 'microphone'
        ? PermissionsAndroid.PERMISSIONS.RECORD_AUDIO
        : PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS
    );
    if (result === PermissionsAndroid.RESULTS.NEVER_ASK_AGAIN)
      native.action(permission === 'microphone' ? 'settings' : 'notifications');
    refresh();
  }
  const settings = button(
    t('Open app settings', 'Abrir ajustes de la app'),
    () => native.action('settings')
  );
  const speech = (
    <View style={s.panel}>
      {select('model')}
      {select('language')}
    </View>
  );
  const shortcuts = (
    <View style={s.panel}>
      {toggle(
        t('Floating icon', 'Icono flotante'),
        'floating',
        t(
          'Drag it to either edge of the screen.',
          'Arrástralo a un lado de la pantalla.'
        )
      )}
      {toggle(
        t('Notification shortcut', 'Acceso en notificaciones'),
        'notification'
      )}
      {state.notification &&
        !state.notifications &&
        row(
          t('Allow notifications', 'Permitir notificaciones'),
          t('Required for this shortcut', 'Necesario para este acceso'),
          () => ask('notifications')
        )}
    </View>
  );
  const historySwitch = toggle(
    t('Save history', 'Guardar historial'),
    'saveHistory',
    t(
      'Keep the last 100 dictations on this device.',
      'Guarda los últimos 100 dictados en este dispositivo.'
    )
  );
  const instructions = t(
    'Tap the field, then tap your shortcut. Speak and tap again to insert the text.',
    'Toca el campo y luego el acceso directo. Habla y vuelve a tocar el acceso para insertar el texto.'
  );
  const general = 'General',
    log = t('History', 'Historial');
  const tabs = (
    <View style={s.tabs}>
      {(['home', 'history'] as const).map((id) => (
        <Pressable
          accessibilityRole="tab"
          accessibilityState={{ selected: page === id }}
          key={id}
          style={[s.tab, page === id && s.active]}
          onPress={() => {
            refresh();
            setPage(id);
          }}
        >
          <Text style={[s.bold, { color: page === id ? c.accent : c.muted }]}>
            {id === 'home' ? general : log}
          </Text>
        </Pressable>
      ))}
    </View>
  );
  const home = (
    <>
      <Text style={s.section}>{t('Dictation', 'Dictado')}</Text>
      {speech}
      <Text style={s.section}>{t('Interface', 'Interfaz')}</Text>
      <View style={s.panel}>{select('appLanguage')}</View>
      <Text style={s.section}>{t('Shortcuts', 'Accesos directos')}</Text>
      {shortcuts}
      <View style={s.panel}>
        {row(
          ready
            ? t('Practice dictation', 'Practicar dictado')
            : t('Finish setup', 'Completar configuración'),
          ready
            ? instructions
            : t(
                'Check permissions and shortcuts.',
                'Revisa los permisos y accesos.'
              ),
          () => {
            setStep(ready ? 4 : 2);
            setPage('setup');
          }
        )}
        {row(
          t('Review setup', 'Revisar configuración'),
          t(
            'Permissions and background activity',
            'Permisos y actividad en segundo plano'
          ),
          () => {
            setStep(0);
            setPage('setup');
          }
        )}
      </View>
    </>
  );
  const clear = t('Clear history', 'Borrar historial');
  const records = (
    <>
      <View style={s.panel}>{historySwitch}</View>
      {history.length === 0 ? (
        <View style={s.empty}>
          <Text style={s.heading}>
            {t('No dictations yet', 'Sin dictados')}
          </Text>
          <Text style={s.body}>
            {state.saveHistory
              ? t(
                  'Your next dictation will appear here.',
                  'Tu próximo dictado aparecerá aquí.'
                )
              : t(
                  'Turn on Save history to keep new dictations.',
                  'Activa Guardar historial para conservar los dictados nuevos.'
                )}
          </Text>
        </View>
      ) : (
        <>
          <View style={s.between}>
            <Text style={s.section}>
              {log} ({history.length})
            </Text>
            <Pressable
              accessibilityRole="button"
              style={s.tap}
              onPress={() =>
                Alert.alert(
                  clear,
                  t(
                    'Delete all saved dictations from this device?',
                    '¿Eliminar todos los dictados guardados en este dispositivo?'
                  ),
                  [
                    { text: t('Cancel', 'Cancelar'), style: 'cancel' },
                    {
                      text: clear,
                      style: 'destructive',
                      onPress: () => save('clearHistory', true),
                    },
                  ]
                )
              }
            >
              <Text style={[s.bold, { color: c.danger }]}>{clear}</Text>
            </Pressable>
          </View>
          <View style={s.panel}>
            {history.map(({ time, text }, i) => (
              <View key={time + '-' + i} style={s.entry}>
                <Text style={s.body}>
                  {new Date(time).toLocaleString(es ? 'es' : 'en')}
                </Text>
                <Text selectable style={s.transcript}>
                  {text}
                </Text>
              </View>
            ))}
          </View>
        </>
      )}
    </>
  );
  const steps = [
    {
      title: t('Welcome to Murmur', 'Te damos la bienvenida a Murmur'),
      description: t(
        'Speak instead of typing. Keep your keyboard and dictate in any compatible text field.',
        'Habla en lugar de escribir. Conserva tu teclado y dicta en cualquier campo de texto compatible.'
      ),
      content: (
        <>
          <View style={s.panel}>
            {select('appLanguage')}
            {historySwitch}
          </View>
          <Text style={s.body}>
            {t(
              'Murmur processes speech on your phone. It never saves recordings. You can clear saved text in History.',
              'Murmur procesa tu voz en el teléfono. Nunca guarda grabaciones. Puedes borrar el texto en Historial.'
            )}
          </Text>
        </>
      ),
    },
    {
      title: t('Choose a speech model', 'Elige un modelo de voz'),
      description: t(
        'All three models work offline. Choose a language or let Murmur detect it each time.',
        'Los tres modelos funcionan sin conexión. Elige un idioma o deja que Murmur lo detecte cada vez.'
      ),
      content: (
        <>
          {speech}
          <Text style={s.body}>
            {state.model.split('-').map(label).join(' · ')}
          </Text>
        </>
      ),
    },
    {
      title: t('Allow dictation', 'Permitir dictado'),
      description: t(
        'Murmur uses Android accessibility to show shortcuts, track the active field and cursor, and insert your dictation. It cannot read surrounding text.',
        'Murmur usa la accesibilidad de Android para mostrar accesos, identificar el campo activo y el cursor e insertar el dictado. No puede leer el texto alrededor del cursor.'
      ),
      content: (
        <>
          <View style={s.panel}>
            {row(
              t('Accessibility', 'Accesibilidad'),
              state.connected
                ? t('Connected', 'Conectado')
                : t(
                    'Open Accessibility and turn on Murmur under downloaded apps.',
                    'Abre Accesibilidad y activa Murmur en las apps descargadas.'
                  ),
              () => native.action('accessibility')
            )}
            {row(
              t('Microphone', 'Micrófono'),
              state.microphone
                ? t('Allowed', 'Permitido')
                : t(
                    'Allow recording when you start dictation.',
                    'Permite grabar cuando inicies el dictado.'
                  ),
              () =>
                state.microphone ? native.action('settings') : ask('microphone')
            )}
          </View>
          {settings}
        </>
      ),
    },
    {
      title: t('Set up shortcuts', 'Configura los accesos'),
      description: t(
        'Choose one or both ways to start and stop dictation.',
        'Elige una o ambas formas de iniciar y detener el dictado.'
      ),
      content: (
        <>
          {shortcuts}
          <Text style={s.section}>
            {t('Keep Murmur running', 'Mantén Murmur activo')}
          </Text>
          <Text style={s.body}>
            {t(
              'If shortcuts disappear, allow background activity in app settings. On Xiaomi, set Battery saver to No restrictions and enable Background autostart.',
              'Si desaparecen los accesos, permite la actividad en segundo plano. En Xiaomi, elige Sin restricciones en Ahorro de batería y activa Inicio automático en segundo plano.'
            )}
          </Text>
          {settings}
          <Text style={s.body}>
            {t(
              'After a force stop, turn Murmur off and on in Accessibility.',
              'Si fuerzas el cierre, desactiva y reactiva Murmur en Accesibilidad.'
            )}
          </Text>
        </>
      ),
    },
    {
      title: t('Try dictation', 'Prueba el dictado'),
      description: instructions,
      content: (
        <>
          <TextInput
            value={practice}
            onChangeText={setPractice}
            onFocus={() => native.practiceFocused(true)}
            onBlur={() => native.practiceFocused(false)}
            multiline
            style={s.input}
            placeholderTextColor={c.muted}
            placeholder={t('Tap here to practice', 'Toca aquí para practicar')}
          />
          {!!practice &&
            button(t('Clear field', 'Vaciar campo'), () => setPractice(''))}
          {!ready &&
            button(t('Check setup', 'Revisar configuración'), () => setStep(2))}
        </>
      ),
    },
  ];
  const current = steps[step];
  const last = step === steps.length - 1;
  const blocked =
    (step === 2 && (!state.connected || !state.microphone)) ||
    (step >= 3 && !ready);
  function finish() {
    save('completed', true);
    setPractice('');
    setPage('home');
    setStep(0);
  }
  const wizard = (
    <>
      <View style={s.track}>
        {steps.map((item, i) => (
          <View
            key={item.title}
            style={[s.bar, i <= step && { backgroundColor: c.accent }]}
          />
        ))}
      </View>
      {step === 0 && (
        <View style={s.wave}>
          {[
            8, 16, 27, 17, 35, 52, 31, 21, 40, 64, 48, 26, 38, 19, 30, 16, 8,
          ].map((height, i) => (
            <View
              key={i}
              style={{
                height,
                width: 5,
                borderRadius: 4,
                backgroundColor: c.accent,
              }}
            />
          ))}
        </View>
      )}
      <Text accessibilityRole="header" style={s.heading}>
        {current.title}
      </Text>
      <Text style={s.intro}>{current.description}</Text>
      {current.content}
      <View style={s.expand} />
      <View style={s.actions}>
        {step > 0 && button(t('Back', 'Atrás'), back)}
        <View style={s.expand}>
          {button(
            last
              ? t('Go to home', 'Ir al inicio')
              : step === 0
              ? t('Get started', 'Empezar')
              : t('Continue', 'Continuar'),
            () => (last ? finish() : setStep(step + 1)),
            true,
            blocked
          )}
        </View>
      </View>
      {!last && (
        <Pressable accessibilityRole="button" style={s.tap} onPress={finish}>
          <Text style={[s.body, { textAlign: 'center' }]}>
            {state.completed
              ? t('Return home', 'Volver al inicio')
              : t('Finish setup later', 'Configurar más tarde')}
          </Text>
        </Pressable>
      )}
    </>
  );
  return (
    <SafeAreaView style={s.root}>
      <StatusBar barStyle={night ? 'light-content' : 'dark-content'} />
      <View style={s.column}>
        <View style={s.header}>
          <View style={s.brand}>
            {[9, 17, 23, 14, 8].map((height, i) => (
              <View
                key={i}
                style={{
                  height,
                  width: 3,
                  borderRadius: 2,
                  backgroundColor: c.accent,
                }}
              />
            ))}
            <Text style={s.title}>Murmur</Text>
          </View>
          {setup ? (
            <Text style={s.body}>
              {step + 1} / {steps.length}
            </Text>
          ) : (
            <View style={s.brand}>
              <View
                style={[s.dot, { backgroundColor: ready ? c.green : c.muted }]}
              />
              <Text style={s.body}>
                {ready
                  ? t('Ready', 'Listo')
                  : t('Setup needed', 'Falta configurar')}
              </Text>
            </View>
          )}
        </View>
        {!setup && tabs}
        <ScrollView
          key={setup ? step : page}
          keyboardShouldPersistTaps="handled"
          contentContainerStyle={s.content}
        >
          {setup ? wizard : page === 'home' ? home : records}
        </ScrollView>
      </View>
      <Modal
        visible={!!picker}
        transparent
        animationType="fade"
        onRequestClose={() => setPicker(undefined)}
      >
        <Pressable
          accessibilityLabel={t('Close', 'Cerrar')}
          style={s.shade}
          onPress={() => setPicker(undefined)}
        />
        {picker && (
          <View style={s.dialog}>
            <ScrollView>
              <Text style={s.dialogTitle}>{titles[picker]}</Text>
              {options[picker].map((id) => {
                const selected = state[picker] === id;
                return (
                  <Pressable
                    key={id}
                    accessibilityRole="radio"
                    accessibilityState={{ checked: selected }}
                    style={[s.row, selected && s.active]}
                    onPress={() => {
                      setPicker(undefined);
                      save(picker, id);
                    }}
                  >
                    <View style={s.expand}>
                      <Text style={s.bold}>{label(id)}</Text>
                      {picker === 'model' && (
                        <Text style={s.body}>
                          {id.split('-').map(label).join(', ')}
                        </Text>
                      )}
                    </View>
                    <View style={[s.radio, selected && s.checked]} />
                  </Pressable>
                );
              })}
            </ScrollView>
          </View>
        )}
      </Modal>
    </SafeAreaView>
  );
}
function styles(c: typeof dark) {
  return StyleSheet.create({
    root: { flex: 1, backgroundColor: c.bg },
    column: { width: '100%', maxWidth: 600, alignSelf: 'center', flex: 1 },
    expand: { flex: 1 },
    center: { alignItems: 'center', justifyContent: 'center' },
    header: {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'space-between',
      paddingHorizontal: 22,
      paddingVertical: 18,
    },
    brand: { flexDirection: 'row', alignItems: 'center', gap: 3 },
    title: {
      fontWeight: '700',
      fontSize: 21,
      letterSpacing: -0.5,
      color: c.fg,
      marginLeft: 8,
    },
    dot: { width: 8, height: 8, borderRadius: 4, marginRight: 5 },
    track: { flexDirection: 'row', gap: 6, marginBottom: 18 },
    bar: { flex: 1, height: 4, borderRadius: 3, backgroundColor: c.line },
    wave: {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'center',
      gap: 5,
      paddingVertical: 24,
    },
    heading: {
      fontSize: 28,
      fontWeight: '700',
      letterSpacing: -0.8,
      color: c.fg,
    },
    intro: { fontSize: 16, lineHeight: 24, color: c.muted, marginBottom: 10 },
    tabs: {
      flexDirection: 'row',
      marginHorizontal: 20,
      padding: 4,
      backgroundColor: c.panel,
      borderRadius: 12,
      borderWidth: 1,
      borderColor: c.line,
    },
    tab: {
      flex: 1,
      minHeight: 44,
      alignItems: 'center',
      justifyContent: 'center',
      borderRadius: 8,
    },
    active: { backgroundColor: c.soft },
    content: {
      paddingHorizontal: 20,
      paddingTop: 14,
      paddingBottom: 20,
      gap: 12,
      flexGrow: 1,
    },
    panel: {
      backgroundColor: c.panel,
      borderColor: c.line,
      borderWidth: 1,
      borderRadius: 12,
      overflow: 'hidden',
    },
    row: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: 14,
      padding: 16,
      borderTopWidth: 1,
      borderColor: c.line,
      marginTop: -1,
      minHeight: 56,
    },
    bold: { color: c.fg, fontSize: 16, fontWeight: '600' },
    body: { fontSize: 14, lineHeight: 21, color: c.muted },
    arrow: { fontSize: 26, color: c.muted },
    section: { fontSize: 15, fontWeight: '600', color: c.muted, marginTop: 8 },
    actions: { flexDirection: 'row', gap: 10, marginTop: 12 },
    button: {
      backgroundColor: c.panel,
      paddingHorizontal: 20,
      minHeight: 52,
      paddingVertical: 12,
      justifyContent: 'center',
      borderRadius: 10,
      borderWidth: 1,
      borderColor: c.line,
    },
    primary: { backgroundColor: c.accent, borderColor: c.accent },
    tap: { minHeight: 48, justifyContent: 'center' },
    pressed: { backgroundColor: c.soft },
    input: {
      minHeight: 148,
      padding: 16,
      textAlignVertical: 'top',
      fontSize: 17,
      color: c.fg,
      backgroundColor: c.panel,
      borderWidth: 1,
      borderColor: c.accent,
      borderRadius: 12,
    },
    empty: { marginTop: 42, gap: 12 },
    between: {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'space-between',
      flexWrap: 'wrap',
    },
    entry: {
      gap: 6,
      padding: 16,
      borderTopWidth: 1,
      borderColor: c.line,
      marginTop: -1,
    },
    transcript: { fontSize: 16, lineHeight: 24, color: c.fg },
    shade: { ...StyleSheet.absoluteFill, backgroundColor: '#0008' },
    dialog: {
      position: 'absolute',
      top: '20%',
      maxHeight: '72%',
      width: '90%',
      maxWidth: 480,
      alignSelf: 'center',
      backgroundColor: c.panel,
      borderRadius: 16,
      overflow: 'hidden',
    },
    dialogTitle: { fontSize: 20, fontWeight: '700', color: c.fg, padding: 20 },
    radio: {
      width: 20,
      height: 20,
      borderRadius: 10,
      borderWidth: 2,
      borderColor: c.muted,
    },
    checked: { borderWidth: 6, borderColor: c.accent },
  });
}

const darkStyles = styles(dark);
const lightStyles = styles(light);
