---
name: TimesDev
colors:
  surface: '#141313'
  surface-dim: '#141313'
  surface-bright: '#3a3939'
  surface-container-lowest: '#0e0e0e'
  surface-container-low: '#1c1b1b'
  surface-container: '#201f1f'
  surface-container-high: '#2a2a2a'
  surface-container-highest: '#353434'
  on-surface: '#e5e2e1'
  on-surface-variant: '#c4c7c8'
  inverse-surface: '#e5e2e1'
  inverse-on-surface: '#313030'
  outline: '#8e9192'
  outline-variant: '#444748'
  surface-tint: '#c6c6c7'
  primary: '#ffffff'
  on-primary: '#2f3131'
  primary-container: '#e2e2e2'
  on-primary-container: '#636565'
  inverse-primary: '#5d5f5f'
  secondary: '#c7c6c6'
  on-secondary: '#303031'
  secondary-container: '#464747'
  on-secondary-container: '#b5b5b5'
  tertiary: '#ffffff'
  on-tertiary: '#342f2d'
  tertiary-container: '#eae1dd'
  on-tertiary-container: '#6a6360'
  error: '#ffb4ab'
  on-error: '#690005'
  error-container: '#93000a'
  on-error-container: '#ffdad6'
  primary-fixed: '#e2e2e2'
  primary-fixed-dim: '#c6c6c7'
  on-primary-fixed: '#1a1c1c'
  on-primary-fixed-variant: '#454747'
  secondary-fixed: '#e3e2e2'
  secondary-fixed-dim: '#c7c6c6'
  on-secondary-fixed: '#1b1c1c'
  on-secondary-fixed-variant: '#464747'
  tertiary-fixed: '#eae1dd'
  tertiary-fixed-dim: '#cec5c1'
  on-tertiary-fixed: '#1f1b19'
  on-tertiary-fixed-variant: '#4b4643'
  background: '#141313'
  on-background: '#e5e2e1'
  surface-variant: '#353434'
typography:
  h1:
    fontFamily: Inter
    fontSize: 24px
    fontWeight: '600'
    lineHeight: 32px
    letterSpacing: -0.02em
  body:
    fontFamily: Inter
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
    letterSpacing: 0em
  label:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: '500'
    lineHeight: 16px
    letterSpacing: 0.02em
  time-display:
    fontFamily: JetBrains Mono
    fontSize: 32px
    fontWeight: '500'
    lineHeight: 40px
    letterSpacing: -0.04em
  time-data:
    fontFamily: JetBrains Mono
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
    letterSpacing: 0em
rounded:
  sm: 0.25rem
  DEFAULT: 0.5rem
  md: 0.75rem
  lg: 1rem
  xl: 1.5rem
  full: 9999px
spacing:
  xs: 4px
  sm: 8px
  md: 16px
  lg: 24px
  xl: 40px
  section: 64px
---

## Brand & Style
This design system is built for focus and technical precision. It caters to developers who value a "quiet" workspace where the interface recedes into the background, allowing the work itself to remain the primary focus. The aesthetic is a blend of **Minimalism** and **Modern Corporate** sensibilities, utilizing a monochrome-first approach with purposeful accents of color to categorize activity. 

The emotional response should be one of sobriety, clarity, and reliability. There are no decorative flourishes; every pixel serves a functional purpose, mirroring the logic-driven nature of programming.

## Colors
This design system utilizes a strictly dark palette to reduce eye strain during long coding sessions. The foundation is built on deep blacks and dark grays, using neutral tones for structural elements. 

Color is reserved exclusively for data visualization and state indication. The "Activity Colors" are saturated enough to be legible against the dark background but should be used sparingly—as small pips, thin progress bars, or label accents—to maintain the sober atmosphere. High contrast is reserved for primary text to ensure maximum readability.

## Typography
The typographic system creates a clear distinction between interface guidance and recorded data. 

**Inter** is used for all UI labels, navigation, and instructional text, providing a neutral and highly legible sans-serif foundation. **JetBrains Mono** is reserved for the "heart" of the application: time values, durations, and timestamps. This monospaced choice ensures that numbers align perfectly in vertical lists and reflects the developer's native environment (the IDE). 

Letter spacing should be tight for headlines to feel cohesive and slightly tracked out for small labels to improve legibility against dark backgrounds.

## Layout & Spacing
The layout follows a **Fixed Grid** philosophy, centered on the screen with a strict maximum width of 860px. This constraint ensures that the user's eye doesn't have to travel far, maintaining a sense of "tool-like" efficiency.

Spacing follows an 8px rhythmic scale. Content should be grouped into logical sections with 40px to 64px of vertical separation. Internal padding within cards should be a consistent 24px (lg) to provide a luxurious amount of whitespace, preventing the dark interface from feeling cramped.

## Elevation & Depth
This design system avoids drop shadows entirely. Depth is communicated through **Tonal Layers** and **Low-Contrast Outlines**. 

The base of the application is the darkest value (#0F0F0F). Interactive elements and containers sit on the Surface (#1A1A1A). Interaction feedback is provided by shifting the background to Surface-elevated (#242424) on hover. Borders (#2E2E2E) act as the primary separator between elements, providing structure without adding visual weight. This flat, stacked approach ensures the UI feels like a single, solid piece of hardware.

## Shapes
The shape language combines oversized corner radii with precise internal geometry. The outer cards use a 28px radius to soften the silhouette of the application. Internal elements, such as nested containers or input areas, use a 16px radius to maintain a harmonious "nested" appearance. 

Buttons are distinct with a 20px radius, while status indicators and tags use a full pill shape. This hierarchy of roundedness helps the user intuitively distinguish between a structural container (card) and an actionable element (button/chip).

## Components

### Buttons
Primary actions use a solid Primary Text (#F0F0F0) background with Background (#0F0F0F) text. Secondary actions use the Surface background with a Border. All buttons must have a 20px radius and 16px horizontal padding.

### Cards
Cards are the primary layout unit. Use Surface (#1A1A1A) for the background and a 28px radius. Do not use borders for cards unless they are nested inside other cards to provide contrast.

### Activity Chips
Pill-shaped (999px) with a subtle 1px border of the corresponding Activity Color. The text inside should use the Mono font at the `label` size.

### Time Entry Row
A list-item component using a horizontal layout. The duration (JetBrains Mono) should be right-aligned, while the task description (Inter) is left-aligned. Use a 1px solid Border bottom to separate entries, omitting it for the last item.

### Inputs
Text inputs should be minimal, using a Surface background and a Border that changes color to Primary Text on focus. No glow or shadow on focus—only a color shift.

### Progress Bars
Used for daily goals. A thick (8px) track in Inactive (#555555) with a filled portion using the "Code" or "Web" activity color. Rounded to a pill shape.