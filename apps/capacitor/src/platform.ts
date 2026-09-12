// Mobile and Android platform detection
export const isMobile = /Android|webOS|iPhone|iPad|iPod/i.test(navigator.userAgent);
export const isAndroid = /Android/i.test(navigator.userAgent);
export const isCapacitor = !!(window as any).Capacitor;
