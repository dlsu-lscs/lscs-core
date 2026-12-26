'use client';

import { useTheme } from 'next-themes';
import Image from 'next/image';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import type { IconType } from 'react-icons';
import {
  FiActivity,
  FiHome,
  FiLink,
  FiLogOut,
  FiMoon,
  FiMoreVertical,
  FiSun,
  FiUpload,
  FiUserCheck,
  FiUsers,
} from 'react-icons/fi';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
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
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from '@/components/ui/sidebar';
import { canSeePeople, canSetDeputies, isDirectoryAdmin } from '@/lib/access';
import type { Me } from '@/lib/api';
import { initials } from '@/lib/format';

export function AppSidebar({ me, onSignOut }: { me: Me; onSignOut: () => void }) {
  const pathname = usePathname();
  const { setOpenMobile } = useSidebar();
  const close = () => setOpenMobile(false);

  const groups: { title?: string; links: { href: string; label: string; icon: IconType }[] }[] = [
    {
      links: [
        { href: '/dashboard', label: 'Dashboard', icon: FiHome },
        ...(canSeePeople(me) ? [{ href: '/people', label: 'People', icon: FiUsers }] : []),
        ...(canSetDeputies(me)
          ? [{ href: '/deputies', label: 'Deputies', icon: FiUserCheck }]
          : []),
      ],
    },
    ...(isDirectoryAdmin(me)
      ? [
          {
            title: 'For directory admins',
            links: [
              { href: '/import', label: 'Import', icon: FiUpload },
              { href: '/tools', label: 'Connected tools', icon: FiLink },
              { href: '/activity', label: 'Activity', icon: FiActivity },
            ],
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
                  <span className="text-xs text-muted-foreground">Members and officers</span>
                </span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <nav aria-label="Main">
          {groups.map(({ title, links }) => (
            <SidebarGroup key={title ?? 'main'}>
              {title && <SidebarGroupLabel>{title}</SidebarGroupLabel>}
              <SidebarGroupContent>
                <SidebarMenu className="gap-1">
                  {links.map(({ href, label, icon: Icon }) => {
                    const current = pathname.startsWith(href);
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
          ))}
        </nav>
      </SidebarContent>
      <SidebarFooter>
        <UserMenu me={me} onSignOut={onSignOut} />
      </SidebarFooter>
    </Sidebar>
  );
}

function UserMenu({ me, onSignOut }: { me: Me; onSignOut: () => void }) {
  const { isMobile } = useSidebar();
  const { resolvedTheme, setTheme } = useTheme();
  const isDark = resolvedTheme !== 'light';
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton size="lg">
              <Avatar className="rounded-lg">
                <AvatarFallback className="rounded-lg bg-primary text-xs font-medium text-primary-foreground">
                  {initials(me.full_name)}
                </AvatarFallback>
              </Avatar>
              <span className="grid flex-1 text-left leading-tight">
                <span className="truncate font-medium">{me.full_name}</span>
                <span className="truncate text-xs text-muted-foreground">
                  {me.positions[0]?.position_name ?? 'Member'}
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
