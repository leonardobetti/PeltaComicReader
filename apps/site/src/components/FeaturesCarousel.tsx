'use client';

import { Carousel, Card } from '@/components/ui/apple-cards-carousel';

const data = [
  {
    category: 'Wayland, GTK-4, Libawaita and Flatpak distribuition',
    title: 'Linux support',
    src: '/Linux_thumb.png',
    lightText: true,
  },
  {
    category: 'Lanczos resampling, auto contrast, matte matches border colour',
    title: 'Image processing',
    src: '/image_processing.jpg',
    lightText: false,
  },
  {
    category: 'MacOS, Windows, Android and Linux version',
    title: 'Cross platform',
    src: '/cross_plataform.png',
    lightText: false,
  },
  {
    category: 'Zombie-apocalypse proof. No cloud, no sync and no account.',
    title: 'Local first',
    src: '/zumbies.jpg',
    lightText: true,
  },
  {
    category: 'Single or double page view. Rotate to landscape for 2page view',
    title: 'Page care',
    src: '/page_care.png',
    lightText: false,
  },

  {
    category: 'Rust tech on the back end. Yes, runs where you already are',
    title: 'Modern stack',
    src: '/rust_backend.jpg',
    lightText: true,
  },
];

export default function FeaturesCarousel() {
  const cards = data.map((card, index) => (
    <Card key={card.title} card={card} index={index} />
  ));

  return (
    <div className="h-full w-full">
      <div className="mx-auto max-w-7xl px-4 text-center md:px-6">
        <h2 className="font-sans text-4xl font-semibold tracking-tight text-neutral-800 md:text-5xl">
          Product features
        </h2>
      </div>
      <Carousel items={cards} />
    </div>
  );
}
