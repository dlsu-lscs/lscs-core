'use client';

import { useTheme } from 'next-themes';
import Image from 'next/image';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { FiHome, FiKey, FiLogOut, FiMoon, FiMoreVertical, FiSun, FiUser } from 'react-icons/fi';
import { MemberAvatar } from '@/components/MemberAvatar';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from '@/components/ui/sidebar';
import { canSeeApiKeys } from '@/lib/access';
import type { Member } from '@/lib/api';

export function AppSidebar({ me, onSignOut }: { me: Member; onSignOut: () => void }) {
  const pathname = usePathname();
  const { setOpenMobile } = useSidebar();
  const close = () => setOpenMobile(false);

  const links = [
    { href: '/dashboard', label: 'Dashboard', icon: FiHome, paths: ['/dashboard'] },
    { href: '/profile', label: 'Profile', icon: FiUser, paths: ['/profile'] },
    ...(canSeeApiKeys(me)
      ? [
          {
            href: '/api-keys',
            label: 'API keys',
            icon: FiKey,
            paths: ['/api-keys', '/request-key'],
          },
        ]
      : []),
  ];
  return (
    <Sidebar collapsible="icon" variant="inset">
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" asChild>
              <Link href="/dashboard" onClick={close}>
                <Image
                  src="/lscs-logo.png"
                  unoptimized
                  alt=""
                  width={32}
                  height={32}
                  className="size-8 shrink-0"
                />
                <span className="grid leading-tight">
                  <span className="font-semibold">LSCS Core</span>
                  <span className="text-xs text-muted-foreground">Members and API keys</span>
                </span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <nav aria-label="Main">
          <SidebarGroup>
            <SidebarGroupContent>
              <SidebarMenu className="gap-1">
                {links.map(({ href, label, icon: Icon, paths }) => {
                  const current = paths.some((path) => pathname.startsWith(path));
                  return (
                    <SidebarMenuItem key={href}>
                      <SidebarMenuButton
                        asChild
                        isActive={current}
                        tooltip={label}
                        // A full-height bar. The button's rounded corners trim its outer edge, and the inner edge stays
                        // straight. A shadow would curve the inner edge too.
                        className="relative h-10 data-[active=true]:[&>svg]:text-gold-text data-[active=true]:before:absolute data-[active=true]:before:inset-y-0 data-[active=true]:before:left-0 data-[active=true]:before:w-[3px] data-[active=true]:before:bg-brand"
                      >
                        <Link
                          href={href}
                          onClick={close}
                          aria-current={current ? 'page' : undefined}
                        >
                          <Icon aria-hidden />
                          <span>{label}</span>
                        </Link>
                      </SidebarMenuButton>
                    </SidebarMenuItem>
                  );
                })}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </nav>
      </SidebarContent>
      <SidebarFooter>
        <UserMenu me={me} onSignOut={onSignOut} />
      </SidebarFooter>
    </Sidebar>
  );
}

function UserMenu({ me, onSignOut }: { me: Member; onSignOut: () => void }) {
  const { isMobile } = useSidebar();
  const { resolvedTheme, setTheme } = useTheme();
  const isDark = resolvedTheme !== 'light';
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton size="lg">
              <MemberAvatar member={me} />
              <span className="grid flex-1 text-left leading-tight">
                <span className="truncate font-medium">{me.full_name}</span>
                <span className="truncate text-xs text-muted-foreground">
                  {me.position_name || 'Member'}
                </span>
              </span>
              <FiMoreVertical aria-hidden />
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          <DropdownMenuContent side={isMobile ? 'top' : 'right'} align="end" className="min-w-52">
            <DropdownMenuItem onSelect={() => setTheme(isDark ? 'light' : 'dark')}>
              {isDark ? <FiSun aria-hidden /> : <FiMoon aria-hidden />}
              Use {isDark ? 'light' : 'dark'} mode
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={onSignOut}>
              <FiLogOut aria-hidden />
              Sign out
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}
