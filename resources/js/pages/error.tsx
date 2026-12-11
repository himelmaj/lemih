interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const messages: Record<number, string> = {
        419: 'Tu sesión ha caducado. Vuelve a cargar la página.',
        429: 'Demasiados intentos. Espera un minuto y vuelve a intentarlo.',
    };

    return (
        <>
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <main className="flex items-center gap-4 text-[#706f6c]">
                    <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
                        {error.status}
                    </span>
                    <p className="text-sm">{messages[error.status] ?? error.message}</p>
                </main>
            </div>
        </>
    );
}
