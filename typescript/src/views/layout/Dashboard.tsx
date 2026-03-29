import type { FC } from 'hono/jsx';
import { Head } from './Head';
import { NavMenu } from '../components/NavMenu';

interface DashboardProps {
  title: string;
  userEmail?: string;
  children: any;
}

export const Dashboard: FC<DashboardProps> = ({ title, userEmail, children }) => (
  <html lang="en">
    <Head title={title} />
    <body class="bg-gray-50 min-h-screen">
      <div class="flex">
        <NavMenu userEmail={userEmail} />
        <main class="flex-1 p-6">
          <div class="max-w-7xl mx-auto">
            <h1 class="text-3xl font-bold text-gray-900 mb-6">{title}</h1>
            {children}
          </div>
        </main>
      </div>
    </body>
  </html>
);
