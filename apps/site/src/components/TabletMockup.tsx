import type { ReactNode } from 'react';
import DemoComicReader from './DemoComicReader';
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
 * Defaults to an interactive graphic-novel demo (show, don't tell).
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
      {children ?? <DemoComicReader />}
    </IpadMockupCard>
  );
}
