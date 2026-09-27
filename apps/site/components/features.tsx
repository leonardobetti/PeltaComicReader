'use client'

import {
  IconBolt,
  IconCloudOff,
  IconDevices,
  IconDragDrop2,
  IconPackage,
  IconSparkles,
} from '@tabler/icons-react'
import { motion } from 'motion/react'

const fadeUp = {
  hidden: { opacity: 0, y: 16 },
  visible: { opacity: 1, y: 0 },
}

const features = [
  {
    icon: IconBolt,
    title: 'Blazing fast',
    description:
      'Built in Rust with GTK4 & libadwaita. Instant startup, buttery scrolling, and an interface that stays out of your way. Wayland-only.',
  },
  {
    icon: IconPackage,
    title: 'Flatpak distribution',
    description:
      "Ships as a Flatpak, so it runs the same way on any Linux distro you're on. No .appimage, no .snap, no compiling from source.",
  },
  {
    icon: IconDevices,
    title: 'Cross-platform',
    description:
      'A Tauri-based build takes Pelta CBR past Linux too, with the same reading experience in the browser, and on macOS, Android, and Windows.',
  },
  {
    icon: IconCloudOff,
    title: 'Zombie-apocalypse proof',
    description:
      'No cloud server, no login to keep, no sync to wait on. Your graphic novels sit on your own hard disk, unplugged from the internet.',
  },
  {
    icon: IconDragDrop2,
    title: 'Behaves like a file opener',
    description:
      'Drag a .cbr, .cbz or .pdf into the window and it opens. No data hoarding also no metadata scraping.',
  },
  {
    icon: IconSparkles,
    title: 'Image processing',
    description:
      'Lanczos resampling for smart upscaling, auto-contrast for readable art in any lighting, and a matte that matches the border to your screen.',
  },
]

export function Features() {
  return (
    <section id="features" className="bg-white text-neutral-900 dark:bg-zinc-950 dark:text-zinc-50">
      <div className="mx-auto max-w-[1100px] px-8 py-24 sm:py-32">
        <motion.h2
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true }}
          transition={{ duration: 0.35, ease: 'easeOut' }}
          variants={fadeUp}
          className="text-balance text-center font-bold font-heading"
          style={{ fontSize: 'clamp(1.8rem, 4vw, 2.6rem)' }}
        >
          Product features
        </motion.h2>

        <ul className="mt-16 grid gap-x-16 gap-y-12 sm:grid-cols-2">
          {features.map((feature, index) => (
            <motion.li
              key={feature.title}
              initial="hidden"
              whileInView="visible"
              viewport={{ once: true }}
              transition={{ duration: 0.35, ease: 'easeOut', delay: index * 0.05 }}
              variants={fadeUp}
              className="grid grid-cols-[2.5rem_1fr] items-start gap-x-3"
            >
              <feature.icon className="h-8 w-8 text-[#ff5216]" stroke={2} aria-hidden="true" />
              <h3 className="self-center font-bold font-heading text-2xl">{feature.title}</h3>

              <div aria-hidden="true" />
              <p className="text-pretty pt-1 text-lg text-neutral-600 leading-8 dark:text-zinc-400">
                {feature.description}
              </p>
            </motion.li>
          ))}
        </ul>
      </div>
    </section>
  )
}
