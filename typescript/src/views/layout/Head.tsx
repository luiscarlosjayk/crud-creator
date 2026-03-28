import type { FC } from 'hono/jsx';

interface HeadProps {
  title: string;
}

export const Head: FC<HeadProps> = ({ title }) => (
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>{title} - CRUD Creator</title>
    <link rel="stylesheet" href="/assets/styles.css" />
    <script src="https://cdn.tailwindcss.com"></script>
    <script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.x.x/dist/cdn.min.js"></script>
    <script defer src="https://cdn.jsdelivr.net/npm/@alpinejs/ajax@3.x.x/dist/cdn.min.js"></script>
  </head>
);
