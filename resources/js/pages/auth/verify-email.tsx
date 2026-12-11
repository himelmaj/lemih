import { Form } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import AccountLayout from '@/layouts/account-layout';

export default function VerifyEmail({ email }: { email: string }) {
    return (
        <AccountLayout
            title="Verifica tu correo"
            footer={
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button type="submit" className="account-link" disabled={processing}>
                            {processing ? 'Cerrando sesión…' : 'Cerrar sesión'}
                        </button>
                    )}
                </Form>
            }
        >
            <p className="text-sm leading-relaxed text-muted-foreground">
                Abre el enlace que enviamos a{' '}
                <strong className="font-medium text-foreground [overflow-wrap:anywhere]">{email}</strong> para activar
                tu cuenta.
            </p>
            <Form action="/verify-email" method="post">
                {({ processing }) => (
                    <Button className="w-full" type="submit" disabled={processing}>
                        {processing ? 'Enviando…' : 'Reenviar enlace'}
                    </Button>
                )}
            </Form>
        </AccountLayout>
    );
}
