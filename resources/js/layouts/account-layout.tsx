import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef } from 'react';

type Props = {
    title: string;
    children: ReactNode;
    footer?: ReactNode;
};

export default function AccountLayout({ title, children, footer }: Props) {
    const { name, status, errors } = usePage<{ name: string; status: string | null }>().props;
    const main = useRef<HTMLElement>(null);

    useEffect(() => {
        if (Object.keys(errors ?? {}).length) {
            main.current?.querySelector<HTMLInputElement>('input[aria-invalid="true"]')?.focus();
        }
    }, [errors]);

    return (
        <main ref={main} className="account-page flex min-h-svh items-center justify-center px-6 py-12">
            <Head title={title} />
            <div className="flex w-full max-w-sm flex-col gap-7">
                <header className="flex flex-col items-start gap-4">
                    <Link href="/" className="text-sm font-medium text-muted-foreground">
                        {name}
                    </Link>
                    <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                </header>
                {status && (
                    <p role="status" className="text-sm leading-relaxed">
                        {status}
                    </p>
                )}
                {children}
                {footer && <footer className="border-t pt-5 text-sm text-muted-foreground">{footer}</footer>}
            </div>
        </main>
    );
}
