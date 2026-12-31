import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  AccessibilityInfo,
  ActivityIndicator,
  AppState,
  Image,
  Modal,
  NativeModules,
  Platform,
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
import type { DimensionValue } from 'react-native';

type MurmurStatus = {
  connected: boolean;
  microphone: boolean;

  notifications: boolean;
  floating: boolean;
  notification: boolean;
  model: string;
  language: string;
};

type ShortcutKey = 'floating' | 'notification';
type LanguageValue = 'auto' | 'en' | 'es';
type BadgeKind = 'ok' | 'todo' | 'neutral';

type Palette = {
  bg: string;
  surface: string;
  surfaceAlt: string;
  border: string;
  text: string;
  muted: string;
  faint: string;
  accent: string;
  onAccent: string;
  accentSoft: string;
  accentText: string;
  pill: string;
  pillOutline: string;
  pillText: string;
  wave: string;
  success: string;
  successBg: string;
  successBorder: string;
  warn: string;
  warnBg: string;
  warnBorder: string;
  danger: string;
  dangerBg: string;
  dangerBorder: string;
  dangerSolid: string;
  onDanger: string;
  switchOff: string;
  overlay: string;
  badgeNeutral: string;
  badgeNeutralText: string;
  progressTrack: string;
  progressFill: string;
  previewBg: string;
};

const LIGHT: Palette = {
  bg: '#f4f1fa',
  surface: '#fcfbff',
  surfaceAlt: '#ece8f6',
  border: '#dad6e2',
  text: '#211f29',
  muted: '#655e75',
  faint: '#8b849b',
  accent: '#503bed',
  onAccent: '#ffffff',
  accentSoft: '#e8e2ff',
  accentText: '#3f2bc4',
  pill: '#201d2b',
  pillOutline: '#514560',
  pillText: '#faf8ff',
  wave: '#c8afff',
  success: '#1d6b46',
  successBg: '#e1f4e9',
  successBorder: '#b7e3cb',
  warn: '#7d4d00',
  warnBg: '#fff1d6',
  warnBorder: '#f0d29a',
  danger: '#a8231b',
  dangerBg: '#fdeae8',
  dangerBorder: '#f3c1bc',
  dangerSolid: '#c22f27',
  onDanger: '#ffffff',
  switchOff: '#c9c2d8',
  overlay: 'rgba(18, 15, 28, 0.56)',
  badgeNeutral: '#e9e5f3',
  badgeNeutralText: '#5f586f',
  progressTrack: '#ddd6ef',
  progressFill: '#503bed',
  previewBg: '#f1eef8',
};

const DARK: Palette = {
  bg: '#111017',
  surface: '#1b1824',
  surfaceAlt: '#282433',
  border: '#3a3448',
  text: '#f3effb',
  muted: '#b0a8c2',
  faint: '#857d96',
  accent: '#a88eff',
  onAccent: '#17102b',
  accentSoft: '#2d2447',
  accentText: '#cdbcff',
  pill: '#201d2b',
  pillOutline: '#514560',
  pillText: '#faf8ff',
  wave: '#c8afff',
  success: '#84e3b5',
  successBg: '#173327',
  successBorder: '#285843',
  warn: '#ffd085',
  warnBg: '#382a13',
  warnBorder: '#5b451f',
  danger: '#ffb4ab',
  dangerBg: '#3d1c1a',
  dangerBorder: '#6b302b',
  dangerSolid: '#c22f27',
  onDanger: '#ffffff',
  switchOff: '#565069',
  overlay: 'rgba(0, 0, 0, 0.66)',
  badgeNeutral: '#2c2738',
  badgeNeutralText: '#c3bcd3',
  progressTrack: '#393348',
  progressFill: '#a88eff',
  previewBg: '#16131e',
};

const LANGUAGES: Array<{ value: LanguageValue; label: string }> = [
  { value: 'auto', label: 'Auto' },
  { value: 'en', label: 'English' },
  { value: 'es', label: 'Español' },
];

const iconSource = require('./icon.png');


function getMurmur() {
  const mod = (NativeModules as unknown as Record<string, unknown>).Murmur as
    | {
        status?: () => Promise<MurmurStatus>;
        action?: (name: string) => void;
        setOption?: (key: string, value: string) => void;
      }
    | undefined;
  return mod;
}

function createStyles(c: Palette) {
  return StyleSheet.create({
    root: { flex: 1, backgroundColor: c.bg },
    scroll: { flex: 1 },
    content: { paddingHorizontal: 16, paddingBottom: 48 },
    column: { width: '100%', maxWidth: 560, alignSelf: 'center' },
    header: {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'space-between',
      gap: 12,
      paddingTop: 16,
      paddingBottom: 14,
      flexWrap: 'wrap',
    },
    brand: { flexDirection: 'row', alignItems: 'center', gap: 12, flexShrink: 1 },
    logoWrap: { width: 44, height: 44, borderRadius: 14, alignItems: 'center', justifyContent: 'center' },
    logo: { width: 30, height: 30, resizeMode: 'contain' },
    brandText: { flexShrink: 1 },
    title: { fontSize: 24, fontWeight: '700', color: c.text, letterSpacing: -0.5 },
    subtitle: { fontSize: 13, color: c.muted, marginTop: 1 },
    errorBanner: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: 10,
      padding: 14,
      borderRadius: 16,
      backgroundColor: c.dangerBg,
      borderWidth: 1,
      borderColor: c.dangerBorder,
      marginBottom: 12,
      flexWrap: 'wrap',
    },
    errorBannerText: { flex: 1, minWidth: 160, color: c.danger, fontSize: 14, fontWeight: '600' },
    loadingCard: {
      marginTop: 32,
      padding: 24,
      borderRadius: 24,
      backgroundColor: c.surface,
      borderWidth: 1,
      borderColor: c.border,
      alignItems: 'center',
      gap: 14,
    },
    loadingText: { fontSize: 15, color: c.muted, textAlign: 'center' },
    card: {
      backgroundColor: c.surface,
      borderRadius: 24,
      borderWidth: 1,
      borderColor: c.border,
      padding: 18,
      marginBottom: 14,
    },
    stepHead: { flexDirection: 'row', alignItems: 'flex-start', gap: 10, marginBottom: 14 },
    stepNum: {
      width: 30,
      height: 30,
      borderRadius: 15,
      backgroundColor: c.accentSoft,
      alignItems: 'center',
      justifyContent: 'center',
      marginTop: 1,
    },
    stepNumText: { color: c.accentText, fontWeight: '700', fontSize: 14 },
    headText: { flex: 1, minWidth: 120 },
    cardTitle: { fontSize: 18, fontWeight: '700', color: c.text, letterSpacing: -0.2 },
    cardSub: { fontSize: 13, color: c.muted, marginTop: 3, lineHeight: 18 },
    badge: { paddingHorizontal: 10, paddingVertical: 5, borderRadius: 999, alignSelf: 'flex-start' },
    badgeOk: { backgroundColor: c.successBg, borderWidth: 1, borderColor: c.successBorder },
    badgeTodo: { backgroundColor: c.warnBg, borderWidth: 1, borderColor: c.warnBorder },
    badgeNeutral: { backgroundColor: c.badgeNeutral },
    badgeText: { fontSize: 12, fontWeight: '700' },
    badgeTextOk: { color: c.success },
    badgeTextTodo: { color: c.warn },
    badgeTextNeutral: { color: c.badgeNeutralText },
    heroRow: { flexDirection: 'row', alignItems: 'center', gap: 12, marginBottom: 14 },
    heroIcon: { width: 46, height: 46, resizeMode: 'contain' },
    heroQuote: { fontSize: 16, fontWeight: '600', color: c.text, lineHeight: 22 },
    caption: { fontSize: 13, color: c.muted, lineHeight: 18, marginTop: 3 },
    metaRow: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      justifyContent: 'space-between',
      gap: 4,
      paddingTop: 12,
      paddingBottom: 12,
      borderTopWidth: 1,
      borderBottomWidth: 1,
      borderColor: c.border,
      marginBottom: 14,
    },
    metaLabel: { fontSize: 13, color: c.muted },
    metaValue: { fontSize: 13, fontWeight: '600', color: c.text },
    label: { fontSize: 12, fontWeight: '700', color: c.muted, letterSpacing: 0.4, textTransform: 'uppercase', marginBottom: 8 },
    segment: { flexDirection: 'row', gap: 8 },
    segmentBtn: {
      flex: 1,
      minHeight: 48,
      paddingHorizontal: 8,
      paddingVertical: 10,
      borderRadius: 14,
      borderWidth: 1,
      borderColor: c.border,
      backgroundColor: c.surfaceAlt,
      alignItems: 'center',
      justifyContent: 'center',
    },
    segmentBtnOn: { backgroundColor: c.accent, borderColor: c.accent },
    segmentText: { fontSize: 14, fontWeight: '600', color: c.text, textAlign: 'center' },
    segmentTextOn: { color: c.onAccent },
    statusBoxRow: { flexDirection: 'row', gap: 10, marginBottom: 14 },
    statusBox: {
      flex: 1,
      minWidth: 110,
      padding: 12,
      borderRadius: 16,
      backgroundColor: c.surfaceAlt,
      borderWidth: 1,
      borderColor: c.border,
    },
    statusBoxLabel: { fontSize: 12, color: c.muted, marginBottom: 6 },
    statusBoxValueRow: { flexDirection: 'row', alignItems: 'center', gap: 6, flexWrap: 'wrap' },
    dot: { width: 8, height: 8, borderRadius: 4 },
    statusBoxValue: { fontSize: 15, fontWeight: '700', color: c.text },
    note: { fontSize: 13, color: c.muted, lineHeight: 18 },
    noteStrong: { fontWeight: '700', color: c.text },
    successBox: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: 10,
      padding: 12,
      borderRadius: 14,
      backgroundColor: c.successBg,
      borderWidth: 1,
      borderColor: c.successBorder,
      marginBottom: 12,
    },
    successBoxText: { flex: 1, color: c.success, fontSize: 14, fontWeight: '600', lineHeight: 19 },
    warnBox: {
      padding: 12,
      borderRadius: 14,
      backgroundColor: c.warnBg,
      borderWidth: 1,
      borderColor: c.warnBorder,
      marginBottom: 12,
    },
    warnBoxText: { color: c.warn, fontSize: 14, lineHeight: 19 },
    errorBox: {
      padding: 12,
      borderRadius: 14,
      backgroundColor: c.dangerBg,
      borderWidth: 1,
      borderColor: c.dangerBorder,
      marginBottom: 12,
    },
    errorBoxText: { color: c.danger, fontSize: 14, lineHeight: 19 },
    row: { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 10 },
    rowGapTop: { marginTop: 12 },
    btn: {
      minHeight: 48,
      paddingHorizontal: 18,
      paddingVertical: 10,
      borderRadius: 24,
      borderWidth: 1,
      borderColor: 'transparent',
      alignItems: 'center',
      justifyContent: 'center',
      flexShrink: 1,
    },
    btnCompact: { paddingHorizontal: 14, minHeight: 48 },
    btnFull: { alignSelf: 'stretch' },
    btnPressed: { opacity: 0.76 },
    btnDisabled: { opacity: 0.45 },
    btnPrimary: { backgroundColor: c.accent },
    btnSecondary: { backgroundColor: c.surfaceAlt, borderColor: c.border },
    btnGhost: { backgroundColor: 'transparent', borderColor: c.border },
    btnDanger: { backgroundColor: c.dangerSolid },
    btnText: { fontSize: 15, fontWeight: '700', textAlign: 'center' },
    btnTextCompact: { fontSize: 14 },
    btnPrimaryText: { color: c.onAccent },
    btnSecondaryText: { color: c.text },
    btnGhostText: { color: c.accentText },
    btnDangerText: { color: c.onDanger },
    noticePill: {
      alignSelf: 'flex-start',
      flexDirection: 'row',
      alignItems: 'center',
      gap: 6,
      paddingHorizontal: 10,
      paddingVertical: 5,
      borderRadius: 999,
      backgroundColor: c.accentSoft,
      marginBottom: 10,
    },
    noticePillText: { color: c.accentText, fontSize: 12, fontWeight: '700' },
    progressWrap: { marginTop: 12 },
    progressTrack: {
      height: 8,
      borderRadius: 4,
      backgroundColor: c.progressTrack,
      overflow: 'hidden',
      flexDirection: 'row',
    },
    progressFill: { backgroundColor: c.progressFill, borderRadius: 4 },
    progressMeta: { flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 8 },
    progressText: { flex: 1, fontSize: 13, color: c.muted, lineHeight: 18 },
    shortcutBlock: { marginTop: 4, marginBottom: 16 },
    shortcutDivider: { height: 1, backgroundColor: c.border, marginBottom: 16 },
    shortcutHead: { flexDirection: 'row', alignItems: 'center', gap: 12, marginBottom: 10 },
    shortcutText: { flex: 1, minWidth: 140 },
    rowTitle: { fontSize: 16, fontWeight: '700', color: c.text },
    rowDesc: { fontSize: 13, color: c.muted, lineHeight: 18, marginTop: 2 },
    previewCanvas: {
      height: 108,
      borderRadius: 16,
      borderWidth: 1,
      borderColor: c.border,
      backgroundColor: c.previewBg,
      overflow: 'hidden',
      justifyContent: 'center',
    },
    previewEditor: {
      position: 'absolute',
      left: 12,
      right: 12,
      top: 12,
      bottom: 12,
      borderRadius: 12,
      backgroundColor: c.surface,
      borderWidth: 1,
      borderColor: c.border,
      padding: 10,
      paddingRight: 64,
    },
    previewTitle: { fontSize: 11, fontWeight: '700', color: c.muted, marginBottom: 7 },
    previewLine: { height: 5, borderRadius: 3, backgroundColor: c.border, marginBottom: 6 },
    floatBubble: {
      position: 'absolute',
      right: 12,
      bottom: 12,
      width: 46,
      height: 46,
      borderRadius: 23,
      borderWidth: 1.5,
      alignItems: 'center',
      justifyContent: 'center',
      shadowColor: '#201d2b',
      shadowOpacity: 0.22,
      shadowRadius: 8,
      shadowOffset: { width: 0, height: 4 },
      elevation: 4,
    },
    floatBubbleIcon: { width: 25, height: 25, resizeMode: 'contain' },
    noticePreview: {
      borderRadius: 16,
      backgroundColor: c.pill,
      borderWidth: 1,
      borderColor: c.pillOutline,
      padding: 12,
      gap: 10,
    },
    noticeTop: { flexDirection: 'row', alignItems: 'center', gap: 7 },
    noticeIcon: { width: 18, height: 18, resizeMode: 'contain' },
    noticeApp: { fontSize: 12, fontWeight: '700', color: c.pillText, flex: 1 },
    noticeTime: { fontSize: 11, color: c.wave },
    noticeBody: { flexDirection: 'row', alignItems: 'center', gap: 10 },
    noticeText: { flex: 1, fontSize: 13, fontWeight: '600', color: c.pillText },
    noticeAction: { paddingHorizontal: 12, paddingVertical: 6, borderRadius: 999, backgroundColor: c.wave },
    noticeActionText: { fontSize: 12, fontWeight: '700', color: c.pill },
    practiceInput: {
      borderWidth: 1.5,
      borderColor: c.border,
      borderRadius: 16,
      backgroundColor: c.surfaceAlt,
      paddingHorizontal: 14,
      paddingVertical: 12,
      minHeight: 96,
      fontSize: 16,
      lineHeight: 23,
      color: c.text,
      textAlignVertical: 'top',
    },
    practiceInputFocused: { borderColor: c.accent, backgroundColor: c.surface },
    practiceInputSuccess: { borderColor: c.success, backgroundColor: c.successBg },
    inputMetaRow: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center', gap: 8, marginTop: 8, flexWrap: 'wrap' },
    inputMeta: { fontSize: 12, color: c.muted, flexShrink: 1 },
    practiceBox: {
      marginTop: 12,
      padding: 12,
      borderRadius: 14,
      backgroundColor: c.surfaceAlt,
      borderWidth: 1,
      borderColor: c.border,
    },
    modelRow: { flexDirection: 'row', alignItems: 'center', gap: 10, marginTop: 12, flexWrap: 'wrap' },
    statusLine: { flexDirection: 'row', alignItems: 'center', gap: 8, flex: 1, minWidth: 140 },
    statusLineText: { fontSize: 14, fontWeight: '600', color: c.text, flexShrink: 1 },
    infoRow: { flexDirection: 'row', alignItems: 'flex-start', gap: 10, paddingVertical: 10 },
    infoDivider: { height: 1, backgroundColor: c.border },
    infoBody: { flex: 1, minWidth: 120 },
    infoTitle: { fontSize: 15, fontWeight: '600', color: c.text },
    infoText: { fontSize: 13, color: c.muted, lineHeight: 18, marginTop: 2 },
    modalBackdrop: { flex: 1, backgroundColor: c.overlay, justifyContent: 'center', padding: 20 },
    modalCard: {
      width: '100%',
      maxWidth: 440,
      alignSelf: 'center',
      backgroundColor: c.surface,
      borderRadius: 24,
      borderWidth: 1,
      borderColor: c.border,
      padding: 20,
    },
    modalTitle: { fontSize: 19, fontWeight: '700', color: c.text, marginBottom: 8, letterSpacing: -0.2 },
    modalBody: { fontSize: 14, color: c.muted, lineHeight: 20, marginBottom: 18 },
    modalActions: { flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'flex-end', gap: 10 },
    footerNote: { fontSize: 12, color: c.faint, textAlign: 'center', lineHeight: 17, marginTop: 6 },
  });
}

type Styles = ReturnType<typeof createStyles>;

type ButtonProps = {
  label: string;
  onPress: () => void;
  s: Styles;
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  compact?: boolean;
  full?: boolean;
  disabled?: boolean;
  accessibilityHint?: string;
};

function Button({ label, onPress, s, variant = 'secondary', compact, full, disabled, accessibilityHint }: ButtonProps) {
  const variantStyle =
    variant === 'primary' ? s.btnPrimary : variant === 'danger' ? s.btnDanger : variant === 'ghost' ? s.btnGhost : s.btnSecondary;
  const textStyle =
    variant === 'primary'
      ? s.btnPrimaryText
      : variant === 'danger'
        ? s.btnDangerText
        : variant === 'ghost'
          ? s.btnGhostText
          : s.btnSecondaryText;
  return (
    <Pressable
      onPress={onPress}
      disabled={disabled}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityHint={accessibilityHint}
      accessibilityState={{ disabled: !!disabled }}
      style={({ pressed }) => [
        s.btn,
        compact && s.btnCompact,
        full && s.btnFull,
        variantStyle,
        pressed && !disabled && s.btnPressed,
        disabled && s.btnDisabled,
      ]}
    >
      <Text style={[s.btnText, compact && s.btnTextCompact, textStyle]}>{label}</Text>
    </Pressable>
  );
}

function Badge({ label, kind, s }: { label: string; kind: BadgeKind; s: Styles }) {
  const box = kind === 'ok' ? s.badgeOk : kind === 'todo' ? s.badgeTodo : s.badgeNeutral;
  const text = kind === 'ok' ? s.badgeTextOk : kind === 'todo' ? s.badgeTextTodo : s.badgeTextNeutral;
  return (
    <View style={[s.badge, box]}>
      <Text style={[s.badgeText, text]}>{label}</Text>
    </View>
  );
}

export default function App() {
  const colorScheme = useColorScheme();
  const isDark = colorScheme === 'dark';
  const colors = isDark ? DARK : LIGHT;
  const s = useMemo(() => createStyles(colors), [colors]);

  const [status, setStatus] = useState<MurmurStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [viewMode, setViewMode] = useState<'auto' | 'setup' | 'settings'>('auto');
  const [permissionModal, setPermissionModal] = useState<ShortcutKey | null>(null);
  const [practiceText, setPracticeText] = useState('');
  const [practiceFocused, setPracticeFocused] = useState(false);
  const [practiceAttempted, setPracticeAttempted] = useState(false);

  const mountedRef = useRef(true);
  const requestSeqRef = useRef(0);
  const appliedSeqRef = useRef(0);
  const pendingPermissionRef = useRef<ShortcutKey | null>(null);
  const timersRef = useRef<Array<ReturnType<typeof setTimeout>>>([]);
  const inputRef = useRef<React.ComponentRef<typeof TextInput>>(null);
  const practiceFocusRequestedRef = useRef(false);

  const clearTimers = useCallback(() => {
    timersRef.current.forEach(clearTimeout);
    timersRef.current = [];
  }, []);

  const refresh = useCallback(async (resolvePending = false) => {
    const mod = getMurmur();
    if (!mod || typeof mod.status !== 'function') {
      if (mountedRef.current) {
        setError('Murmur is not available in this build.');
        setLoading(false);
      }
      return;
    }
    const seq = ++requestSeqRef.current;
    try {
      const next = await mod.status();
      if (!mountedRef.current || seq < appliedSeqRef.current) return;
      appliedSeqRef.current = seq;
      const normalized: MurmurStatus = {
        connected: !!next.connected,
        microphone: !!next.microphone,

        notifications: !!next.notifications,
        floating: !!next.floating,
        notification: !!next.notification,
        model: typeof next.model === 'string' ? next.model : 'missing',
        language: typeof next.language === 'string' ? next.language : 'auto',
      };
      const pending = pendingPermissionRef.current;
      if (pending) {
        const permitted = pending === 'floating' ? true : normalized.notifications;
        if (permitted) {
          try {
            mod.setOption?.(pending, 'true');
          } catch {
            // The switch still reflects the native state on the next refresh.
          }
          if (pending === 'floating') normalized.floating = true;
          else normalized.notification = true;
          pendingPermissionRef.current = null;
        } else if (resolvePending) {
          pendingPermissionRef.current = null;
        }
      }
      setStatus(normalized);
      setError(null);
    } catch {
      if (mountedRef.current) setError('Could not read Murmur status. Try again.');
    } finally {
      if (mountedRef.current) setLoading(false);
    }
  }, []);

  const scheduleRefresh = useCallback(
    (delays: number[], resolvePending = false) => {
      delays.forEach((ms) => {
        const timer = setTimeout(() => {
          if (mountedRef.current) void refresh(resolvePending);
        }, ms);
        timersRef.current.push(timer);
      });
    },
    [refresh],
  );

  useEffect(() => {
    mountedRef.current = true;
    void refresh(false);
    const subscription = AppState.addEventListener('change', (state) => {
      if (state === 'active') { void refresh(true); scheduleRefresh([700, 1800]); }
    });
    return () => {
      mountedRef.current = false;
      subscription.remove();
      clearTimers();
    };
  }, [clearTimers, refresh, scheduleRefresh]);


  const runAction = useCallback((name: string) => {
    try {
      getMurmur()?.action?.(name);
    } catch {
      setError('That action is not available right now.');
    }
  }, []);

  const runActionRef = useRef(runAction);
  runActionRef.current = runAction;

  useEffect(() => {
    if (!practiceFocused || practiceText.length > 0 || status?.microphone) return;
    if (practiceFocusRequestedRef.current) return;
    practiceFocusRequestedRef.current = true;
    runActionRef.current('microphone');
    scheduleRefresh([800, 2200, 4500]);
  }, [practiceFocused, practiceText, scheduleRefresh, status?.microphone]);

  const setOption = useCallback((key: 'floating' | 'notification' | 'language', value: string) => {
    try {
      getMurmur()?.setOption?.(key, value);
    } catch {
      setError('Could not save that setting.');
      return;
    }
    setStatus((prev) => {
      if (!prev) return prev;
      if (key === 'floating') return { ...prev, floating: value === 'true' };
      if (key === 'notification') return { ...prev, notification: value === 'true' };
      return { ...prev, language: value };
    });
    scheduleRefresh([350]);
  }, [scheduleRefresh]);

  const toggleShortcut = useCallback(
    (key: ShortcutKey, value: boolean) => {
      if (!status) return;
      const permitted = key === 'floating' || status.notifications;
      if (!permitted) {
        setPermissionModal(key);
        return;
      }
      if (viewMode === 'auto') setViewMode(status.connected && status.microphone && (status.floating || status.notification) ? 'settings' : 'setup');
      setOption(key, value ? 'true' : 'false');
    },
    [setOption, status, viewMode],
  );

  const requestPermission = useCallback(
    (key: ShortcutKey) => {
      pendingPermissionRef.current = key;
      setPermissionModal(null);
      runAction('notifications');
      scheduleRefresh([900, 2200, 4500]);
    },
    [runAction, scheduleRefresh],
  );

  const openShortcutSetup = useCallback((key: ShortcutKey) => {
    setPermissionModal(key);
  }, []);

  const focusPractice = useCallback(() => {
    if (!practiceText) {
      practiceFocusRequestedRef.current = false;
      setPracticeAttempted(true);
    }
    setTimeout(() => inputRef.current?.focus(), 30);
  }, [practiceText]);

  const clearPractice = useCallback(() => {
    setPracticeText('');
    setPracticeAttempted(false);
    practiceFocusRequestedRef.current = false;
    setTimeout(() => inputRef.current?.focus(), 40);
  }, []);

  const onPracticeFocus = useCallback(() => {
    setPracticeFocused(true);
    setPracticeAttempted(true);
  }, []);

  const onPracticeBlur = useCallback(() => {
    setPracticeFocused(false);
    practiceFocusRequestedRef.current = false;
  }, []);

  const onPracticeChange = useCallback((value: string) => {
    setPracticeText(value);
  }, []);

  const setupComplete = !!status && status.model === 'ready' && status.connected && status.microphone && (status.floating || status.notification);
  const effectiveView: 'setup' | 'settings' = viewMode === 'auto' ? (setupComplete ? 'settings' : 'setup') : viewMode;

  const modelReady = !!status && status.model === 'ready';
  const practiceInserted = practiceText.trim().length > 0;
  const practiceFailed = practiceAttempted && !practiceInserted && !!status && !practiceFocused;

  const stepHead = (num: string | null, title: string, subtitle: string, badge?: { label: string; kind: BadgeKind }) => (
    <View style={s.stepHead}>
      {num ? (
        <View style={s.stepNum}>
          <Text style={s.stepNumText}>{num}</Text>
        </View>
      ) : null}
      <View style={s.headText}>
        <Text style={s.cardTitle} accessibilityRole="header">
          {title}
        </Text>
        <Text style={s.cardSub}>{subtitle}</Text>
      </View>
      {badge ? <Badge label={badge.label} kind={badge.kind} s={s} /> : null}
    </View>
  );

  const renderLanguage = () => (
    <View>
      <Text style={s.label}>Language</Text>
      <View style={s.segment} accessibilityRole="radiogroup">
        {LANGUAGES.map((option) => {
          const active = status?.language === option.value;
          return (
            <Pressable
              key={option.value}
              onPress={() => setOption('language', option.value)}
              accessibilityRole="radio"
              accessibilityState={{ checked: active }}
              accessibilityLabel={`Language ${option.label}`}
              style={({ pressed }) => [s.segmentBtn, active && s.segmentBtnOn, pressed && s.btnPressed]}
            >
              <Text style={[s.segmentText, active && s.segmentTextOn]}>{option.label}</Text>
            </Pressable>
          );
        })}
      </View>
      <Text style={[s.caption, { marginTop: 8 }]}>
        Auto detects the spoken language. Choose English or Spanish to set it manually.
      </Text>
    </View>
  );


  const renderShortcutBlock = (key: ShortcutKey) => {
    if (!status) return null;
    const isFloating = key === 'floating';
    const permitted = isFloating || status.notifications;
    const enabled = isFloating ? status.floating : status.notification;
    const title = isFloating ? 'Floating icon' : 'Notification';
    const description = isFloating
      ? 'Drag the icon to move it. Tap once to start and again to stop.'
      : permitted
        ? enabled
          ? 'On · A quiet Start dictation action appears in your notification shade.'
          : 'Off · A silent notification with Start dictation in your shade.'
        : 'Off · Needs notification permission. Android asks before Murmur can post the notification.';

    return (
      <View style={isFloating ? s.shortcutBlock : [s.shortcutBlock, { marginBottom: 0 }]}>
        <View style={s.shortcutHead}>
          <View style={s.shortcutText}>
            <Text style={s.rowTitle}>{title}</Text>
            <Text style={s.rowDesc}>{description}</Text>
          </View>
          {permitted ? (
            <Switch
              value={enabled}
              onValueChange={(value) => toggleShortcut(key, value)}
              trackColor={{ false: colors.switchOff, true: colors.accent }}
              thumbColor={isDark ? '#f6f2ff' : '#ffffff'}
              ios_backgroundColor={colors.switchOff}
              accessibilityRole="switch"
              accessibilityLabel={title}
              accessibilityState={{ checked: enabled }}
            />
          ) : (
            <Button label="Set up" s={s} compact onPress={() => openShortcutSetup(key)} accessibilityHint={`Explains and opens ${title} permission`} />
          )}
        </View>
        {isFloating ? (
          <View style={s.previewCanvas} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
            <View style={s.previewEditor}>
              <Text style={s.previewTitle}>Notes</Text>
              <View style={[s.previewLine, { width: '86%' }]} />
              <View style={[s.previewLine, { width: '64%' }]} />
              <View style={[s.previewLine, { width: '42%' }]} />
            </View>
            <View
              style={[
                s.floatBubble,
                { backgroundColor: colors.pill, borderColor: colors.pillOutline, opacity: enabled ? 0.76 : 0.28 },
              ]}
            >
              <Image source={iconSource} style={s.floatBubbleIcon} />
            </View>
          </View>
        ) : (
          <View style={[s.noticePreview, { opacity: enabled ? 1 : 0.46 }]} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
            <View style={s.noticeTop}>
              <Image source={iconSource} style={s.noticeIcon} />
              <Text style={s.noticeApp}>Murmur</Text>
              <Text style={s.noticeTime}>now</Text>
            </View>
            <View style={s.noticeBody}>
              <Text style={s.noticeText}>Start dictation</Text>
              <View style={s.noticeAction}>
                <Text style={s.noticeActionText}>Start</Text>
              </View>
            </View>
          </View>
        )}
      </View>
    );
  };

  const renderShortcutControls = () => (
    <View>
      {renderShortcutBlock('floating')}
      <View style={s.shortcutDivider} />
      {renderShortcutBlock('notification')}
    </View>
  );

  const renderPracticeCard = (stepNumber: string | null) => {
    if (!status) return null;
    const micDenied = !status.microphone;
    const accessMissing = !status.connected;
    const showHelper = practiceFocused && !practiceInserted;
    const showFailed = practiceFailed;

    return (
      <View style={s.card}>
        {stepNumber !== null
          ? stepHead(stepNumber, 'Try it here', 'Focus an empty field, then dictate a sentence.', {
              label: practiceInserted ? 'Worked' : 'Practice',
              kind: practiceInserted ? 'ok' : 'neutral',
            })
          : stepHead(null, 'Practice', 'Tap the field, then dictate with Murmur.', {
              label: practiceInserted ? 'Worked' : 'Try it',
              kind: practiceInserted ? 'ok' : 'neutral',
            })}
        <TextInput
          ref={inputRef}
          value={practiceText}
          onChangeText={onPracticeChange}
          onFocus={onPracticeFocus}
          onBlur={onPracticeBlur}
          editable
          multiline
          placeholder="Tap here and say a sentence…"
          placeholderTextColor={colors.faint}
          style={[
            s.practiceInput,
            practiceFocused && s.practiceInputFocused,
            practiceInserted && s.practiceInputSuccess,
          ]}
          accessibilityLabel="Practice dictation field"
          accessibilityHint="Focus this field, then use Murmur to dictate a test sentence"
          allowFontScaling
        />
        <View style={s.inputMetaRow}>
          <Text style={s.inputMeta}>
            {practiceInserted ? 'Text is in the field.' : practiceFocused ? 'Field is focused.' : 'Field is empty.'}
          </Text>

        </View>

        {!practiceInserted && !showHelper && !showFailed ? (
          <Text style={[s.caption, { marginTop: 12 }]}>
            {micDenied
              ? 'Microphone access is required to capture your voice. Murmur keeps audio in memory and never saves recordings. Tapping the field asks for permission.'
              : accessMissing
                ? 'Enable Murmur in Accessibility settings first.'
                : 'Tap the floating icon or notification to start. Tap Stop when you finish.'}
          </Text>
        ) : null}

        {showHelper ? (
          <View style={s.practiceBox}>
            {!status.microphone ? (
              <>
                <Text style={s.note}>
                  <Text style={s.noteStrong}>Microphone is off. </Text>
                  Murmur needs access to hear your sentence. Audio stays in memory and is discarded after insertion.
                </Text>
                <View style={[s.row, s.rowGapTop]}>
                  <Button
                    label="Allow microphone"
                    s={s}
                    variant="primary"
                    onPress={() => {
                      runAction('microphone');
                      scheduleRefresh([800, 2200, 4500]);
                    }}
                  />
                  <Button label="App settings" s={s} onPress={() => runAction('settings')} />
                </View>
              </>
            ) : !status.connected ? (
              <Text style={s.note}>Enable Murmur in Accessibility settings first.</Text>
            ) : (
              <Text style={s.note}>
                <Text style={s.noteStrong}>Ready for your test. </Text>
                Tap the floating icon or notification, say one sentence, then tap Stop.
              </Text>
            )}
          </View>
        ) : null}

        {practiceInserted ? (
          <View style={[s.successBox, { marginTop: 12, marginBottom: 0 }]}>
            <Text style={s.successBoxText}>Inserted. Your text is now in the field.</Text>
            <Button label="Try again" s={s} compact onPress={clearPractice} />
          </View>
        ) : null}

        {showFailed ? (
          <View style={s.practiceBox}>
            <Text style={s.errorBoxText}>No text was inserted. The field is unchanged.</Text>
            <View style={[s.row, s.rowGapTop]}>
              {!status.microphone ? (
                <>
                  <Button
                    label="Allow microphone"
                    s={s}
                    variant="primary"
                    onPress={() => {
                      runAction('microphone');
                      scheduleRefresh([800, 2200, 4500]);
                    }}
                  />
                  <Button label="App settings" s={s} onPress={() => runAction('settings')} />
                </>
              ) : null}

              <Button label="Try again" s={s} variant={status.microphone && status.connected && status.model === 'ready' ? 'primary' : 'ghost'} onPress={focusPractice} />
            </View>
          </View>
        ) : null}
      </View>
    );
  };

  const renderAccessStep = () => (
    <View style={s.card}>
      {stepHead('2', 'Keep your keyboard', 'Enable Murmur in Android Accessibility settings.', {
        label: status?.connected ? 'Connected' : 'Set up',
        kind: status?.connected ? 'ok' : 'neutral',
      })}
      <Text style={s.note}>
        Murmur uses accessibility access to show shortcuts, track the active text field and cursor, and insert your dictation when you tap Stop. It does not read surrounding text or save recordings. Audio stays on this phone.
      </Text>
      <View style={s.rowGapTop}>
        <Button label={status?.connected ? 'Manage accessibility' : 'Continue to accessibility settings'} s={s} variant="primary" onPress={() => runAction('accessibility')} />
      </View>
      {!status?.microphone && <View style={s.rowGapTop}>
        <Button label="Allow microphone" s={s} onPress={() => {runAction('microphone'); scheduleRefresh([700, 2000, 5000]);}} />
      </View>}
    </View>
  );


  const renderModelStorage = () => (
    <View style={s.card}>
      {stepHead(null, 'Speech recognition', 'English, Spanish, Italian and Portuguese. Works offline.')}
      <View style={[s.metaRow, { marginTop: 0 }]}>
        <Text style={s.metaLabel}>Model</Text>
        <Text style={s.metaValue}>Telegram TinyASR · Included</Text>
      </View>
    </View>
  );

  const renderSetupView = () => (
    <View>
      <View style={s.card}>
        {stepHead('1', 'Speak into any text field', 'Dictate offline in English, Spanish, Italian or Portuguese.', {
          label: modelReady ? 'Ready' : 'Set up',
          kind: modelReady ? 'ok' : 'neutral',
        })}
        <View style={s.heroRow}>
          <Image source={iconSource} style={s.heroIcon} accessibilityLabel="Murmur logo" />
          <View style={{ flex: 1 }}>
            <Text style={s.heroQuote}>“Meet Ana at the front desk at nine.”</Text>
            <Text style={s.caption}>Say it. Murmur types it at your cursor.</Text>
          </View>
        </View>
        <View style={s.metaRow}>
          <Text style={s.metaLabel}>Offline model</Text>
          <Text style={s.metaValue}>Telegram TinyASR · Included</Text>
        </View>
        {renderLanguage()}
        <View style={{ height: 14 }} />
      </View>
      {renderAccessStep()}
      <View style={s.card}>
        {stepHead('3', 'Choose shortcuts', 'Enable one or both shortcuts. Tap a text field before starting.', {
          label: status?.floating || status?.notification ? 'Ready' : 'Choose one',
          kind: 'neutral',
        })}
        {renderShortcutControls()}
      </View>
      {renderPracticeCard('4')}
    </View>
  );

  const renderSettingsView = () => (
    <View>
      <View style={s.card}>
        {stepHead(null, 'Shortcuts', 'Start dictation from a floating icon or a quiet notification. You can enable either or both.')}
        {renderShortcutControls()}
      </View>
      {renderPracticeCard(null)}
      <View style={s.card}>
        {stepHead(null, 'Language', 'Choose the language Murmur listens for.')}
        {renderLanguage()}
      </View>
      {renderModelStorage()}
      
    </View>
  );

  const errorBanner = error ? (
    <View style={s.errorBanner}>
      <Text style={s.errorBannerText}>{error}</Text>
      <Button label="Retry" s={s} compact onPress={() => void refresh(true)} />
    </View>
  ) : null;

  return (
    <View style={s.root}>
      <StatusBar barStyle={isDark ? 'light-content' : 'dark-content'} />
      <ScrollView
        style={s.scroll}
        contentContainerStyle={[s.content, { paddingTop: Platform.OS === 'android' ? (StatusBar.currentHeight ?? 0) + 12 : 0 }]}
        keyboardShouldPersistTaps="handled"
        showsVerticalScrollIndicator={false}
      >
        <View style={s.column}>
          <View style={s.header}>
            <View style={s.brand}>
              <View style={s.logoWrap}>
                <Image source={iconSource} style={s.logo} accessibilityLabel="Murmur" />
              </View>
              <View style={s.brandText}>
                <Text style={s.title} accessibilityRole="header">
                  Murmur
                </Text>
                <Text style={s.subtitle}>Offline dictation</Text>
              </View>
            </View>
            {status ? (
              <Button
                label={effectiveView === 'setup' ? 'Open settings' : 'Setup guide'}
                s={s}
                compact
                variant="secondary"
                onPress={() => setViewMode(effectiveView === 'setup' ? 'settings' : 'setup')}
              />
            ) : null}
          </View>
          {errorBanner}
          {loading && !status ? (
            <View style={s.loadingCard}>
              <ActivityIndicator size="large" color={colors.accent} />
              <Text style={s.loadingText}>Checking Murmur status…</Text>
            </View>
          ) : !status ? (
            <View style={s.loadingCard}>
              <Text style={s.loadingText}>Murmur status is not available.</Text>
              <Button label="Try again" s={s} variant="primary" onPress={() => void refresh(true)} />
            </View>
          ) : effectiveView === 'setup' ? (
            renderSetupView()
          ) : (
            renderSettingsView()
          )}
          <Text style={s.footerNote}>Audio stays on this phone. Murmur never sends recordings to a cloud service.</Text>
        </View>
      </ScrollView>

      <Modal visible={permissionModal !== null} transparent animationType="fade" onRequestClose={() => setPermissionModal(null)} statusBarTranslucent>
        <View style={s.modalBackdrop}>
          <View style={s.modalCard} accessibilityViewIsModal>
            <Text style={s.modalTitle}>
              Allow notifications
            </Text>
            <Text style={s.modalBody}>
              Allow Murmur to show Start, Stop and Cancel in your notification shade. Your transcript stays private.
            </Text>
            <View style={s.modalActions}>
              <Button label="Not now" s={s} variant="ghost" onPress={() => setPermissionModal(null)} />
              <Button
                label="Continue"
                s={s}
                variant="primary"
                onPress={() => {
                  if (permissionModal) requestPermission(permissionModal);
                }}
              />
            </View>
          </View>
        </View>
      </Modal>

    </View>
  );
}
