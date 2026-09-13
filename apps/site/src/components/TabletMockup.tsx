import type { ReactNode } from 'react';
import {
  IpadMockupCard,
  type IpadFrameVariant,
} from './mockups/tablet-mockup-card';

interface TabletMockupProps {
  children?: ReactNode;
  className?: string;
  variant?: IpadFrameVariant;
  showCamera?: boolean;
}

/**
 * Portrait iPad frame for product demos (Opensource UI IpadMockupCard).
 * Pass video or image slideshow as children — they fill the screen area.
 */
export default function TabletMockup({
  children,
  className,
  variant = 'spaceGray',
  showCamera = true,
}: TabletMockupProps) {
  return (
    <IpadMockupCard
      className={className}
      variant={variant}
      showCamera={showCamera}
    >
      {children ?? <TabletPlaceholder />}
    </IpadMockupCard>
  );
}

function TabletPlaceholder() {
  return (
    <div className="flex h-full w-full flex-col items-center justify-center gap-3 bg-linear-to-b from-gray-50 to-gray-200 px-6 text-center">
      <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-white shadow-sm">
        <img src="/icon.svg" alt="" className="h-9 w-9" width="36" height="36" />
      </div>
      <p className="text-sm font-medium text-gray-700">Pelta Comic Reader</p>
      <p className="max-w-[12rem] text-xs leading-relaxed text-gray-500">
        Demo video or screenshots coming soon
      </p>
    </div>
  );
}
